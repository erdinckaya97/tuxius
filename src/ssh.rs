use crate::i18n::{fill, t};
use crate::keys;
use crate::store::{Auth, Server};
use anyhow::{Context, Result, bail};
#[cfg(unix)]
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// When set, the binary acts as an `SSH_ASKPASS` helper and prints this value.
pub const ASKPASS_ENV: &str = "TUXIUS_ASKPASS_SECRET";

/// Called by ssh with the prompt text as the first argument.
pub fn askpass(secret: &str) -> i32 {
    let prompt = std::env::args().nth(1).unwrap_or_default().to_lowercase();
    if prompt.contains("password") {
        println!("{secret}");
        0
    } else {
        1
    }
}

fn stderr(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("Warning: Permanently added"))
        .collect();
    if lines.is_empty() {
        "connection failed".into()
    } else {
        lines.join(" ")
    }
}

/// `password` forces password login via the askpass helper; otherwise the
/// server's saved auth method is used.
fn command(server: &Server, password: Option<&str>, extra: &[&str]) -> Result<Command> {
    let mut cmd = Command::new("ssh");
    cmd.arg("-p").arg(server.port.to_string()).args([
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "ServerAliveInterval=15",
        "-o",
        "ConnectTimeout=10",
        "-o",
        "GSSAPIAuthentication=no",
    ]);
    match (password, server.auth) {
        (Some(pw), _) => {
            cmd.args([
                "-o",
                "PubkeyAuthentication=no",
                "-o",
                "PreferredAuthentications=keyboard-interactive,password",
                "-o",
                "NumberOfPasswordPrompts=1",
            ]);
            cmd.env("SSH_ASKPASS", std::env::current_exe()?)
                .env("SSH_ASKPASS_REQUIRE", "force")
                .env(ASKPASS_ENV, pw);
            // OpenSSH < 8.4 ignores SSH_ASKPASS_REQUIRE and only uses askpass with DISPLAY set.
            if std::env::var_os("DISPLAY").is_none() {
                cmd.env("DISPLAY", ":0");
            }
        }
        (None, Auth::Key) => {
            cmd.arg("-i")
                .arg(keys::path(server.key_name())?)
                .args(["-o", "IdentitiesOnly=yes"]);
        }
        (None, Auth::Password) => {}
    }
    cmd.args(extra).arg("--").arg(server.target());
    Ok(cmd)
}

fn run(mut cmd: Command) -> Result<()> {
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .context("could not run ssh (is OpenSSH installed?)")?;
    if out.status.success() {
        Ok(())
    } else {
        bail!("{}", stderr(&out.stderr))
    }
}

/// Uses the password once to append the public half of `key` to the server's
/// `authorized_keys`, then verifies that key login works.
pub fn install_key(server: &Server, password: &str, key: &str) -> Result<()> {
    if key == keys::DEFAULT {
        keys::ensure_default()?;
    }
    let pubkey = keys::public_key(key)?;
    let script = format!(
        "umask 077; mkdir -p ~/.ssh && touch ~/.ssh/authorized_keys && \
         (grep -qxF '{pubkey}' ~/.ssh/authorized_keys || echo '{pubkey}' >> ~/.ssh/authorized_keys)"
    );
    let mut cmd = command(server, Some(password), &["-o", "ControlMaster=no"])?;
    cmd.arg(script);
    run(cmd)?;
    verify_key(server, key)
}

pub fn verify_key(server: &Server, key: &str) -> Result<()> {
    let mut probe = server.clone();
    probe.auth = Auth::Key;
    probe.key = Some(key.to_string());
    let mut cmd = command(&probe, None, &["-o", "BatchMode=yes", "-o", "ControlMaster=no"])?;
    cmd.arg("true");
    run(cmd).context(t().key_login_failed)
}

/// Removes the server's key from its `authorized_keys`, logging in with that key.
pub fn revoke_key(server: &Server) -> Result<()> {
    let pubkey = keys::public_key(server.key_name())?;
    let blob = pubkey
        .split_whitespace()
        .nth(1)
        .context("unexpected public key format")?;
    let script = format!(
        "f=~/.ssh/authorized_keys; [ -f \"$f\" ] || exit 0; \
         grep -vF '{blob}' \"$f\" > \"$f.tuxius\"; cat \"$f.tuxius\" > \"$f\"; rm -f \"$f.tuxius\""
    );
    let mut cmd = command(server, None, &["-o", "BatchMode=yes", "-o", "ControlMaster=no"])?;
    cmd.arg(script);
    run(cmd)
}

pub fn check_password(server: &Server, password: &str) -> Result<()> {
    let mut cmd = command(server, Some(password), &["-o", "ControlMaster=no"])?;
    cmd.arg("true");
    run(cmd)
}

#[cfg(unix)]
fn socket_id(server: &Server) -> String {
    // 64-bit FNV-1a hash keeps socket filenames short and distinct across
    // servers, targets, and auth methods.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(server.name.as_bytes());
    mix(server.user.as_bytes());
    mix(server.host.as_bytes());
    mix(&server.port.to_be_bytes());
    mix(&[match server.auth {
        Auth::Key => 1,
        Auth::Password => 2,
    }]);
    if server.auth == Auth::Key {
        mix(server.key_name().as_bytes());
    }
    format!("{h:016x}")
}

#[cfg(unix)]
fn control_path_in(base: &std::path::Path, server: &Server) -> Option<PathBuf> {
    let dir = base.join("ctl");
    let path = dir.join(socket_id(server));
    // macOS limits Unix socket paths to 104 bytes, and OpenSSH appends a
    // 17-byte random suffix while creating the socket.
    if path.as_os_str().len() > 80 {
        return None;
    }
    crate::private::create_dir(&dir).ok()?;
    Some(path)
}

#[cfg(unix)]
fn control_path(server: &Server) -> Option<String> {
    let base = crate::store::config_dir().ok()?;
    let path = control_path_in(&base, server)?;
    Some(path.to_str()?.replace('%', "%%"))
}

/// Hands the terminal to ssh: an interactive session, or `remote` run on the
/// server when it's not empty. Exits with ssh's status on Windows; replaces
/// the process elsewhere.
fn session_command(server: &Server, remote: &[String]) -> Result<Command> {
    if server.auth == Auth::Key && !keys::exists(server.key_name()) {
        bail!(fill(t().key_missing, &[server.key_name(), &server.name]));
    }
    let password = server.saved_password()?;
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut extra = vec![
        "-o".to_string(),
        "ServerAliveCountMax=20".to_string(),
        "-o".to_string(),
        "TCPKeepAlive=no".to_string(),
        // Many Wi-Fi routers and ISPs mishandle DSCP/TOS QoS markings
        // (OpenSSH's default `lowdelay throughput`), causing interactive lag.
        "-o".to_string(),
        "IPQoS=none".to_string(),
    ];
    #[cfg(unix)]
    if let Some(ctl) = control_path(server) {
        extra.extend([
            "-o".to_string(),
            "ControlMaster=auto".to_string(),
            "-o".to_string(),
            "ControlPersist=10m".to_string(),
            "-o".to_string(),
            format!("ControlPath={ctl}"),
        ]);
    }
    let extra_refs: Vec<&str> = extra.iter().map(String::as_str).collect();
    let mut cmd = command(server, password.as_deref(), &extra_refs)?;
    cmd.args(remote);
    Ok(cmd)
}

/// Runs ssh as a child and waits, so the caller (the menu) gets control back
/// after the remote shell exits. Returns ssh's exit code.
pub fn session(server: &Server) -> Result<i32> {
    let status = session_command(server, &[])?
        .status()
        .context("could not run ssh (is OpenSSH installed?)")?;
    Ok(status.code().unwrap_or(1))
}

/// Replaces this process with ssh, so its exit code reaches the shell unchanged.
pub fn connect(server: &Server, remote: &[String]) -> Result<()> {
    let mut cmd = session_command(server, remote)?;
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(cmd.exec()).context("could not start ssh")
    }
    #[cfg(not(unix))]
    {
        let status = cmd
            .status()
            .context("could not run ssh (is OpenSSH installed?)")?;
        std::process::exit(status.code().unwrap_or(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_server(name: &str, auth: Auth) -> Server {
        Server {
            name: name.into(),
            host: "10.0.0.1".into(),
            user: "root".into(),
            port: 22,
            auth,
            key: None,
            password: None,
            keychain: false,
            last_used: None,
            order: None,
            changed: None,
        }
    }

    #[test]
    fn command_disables_gssapi() {
        let server = sample_server("web", Auth::Password);
        let cmd = command(&server, None, &[]).unwrap();
        let args: Vec<&str> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
        assert!(args.contains(&"GSSAPIAuthentication=no"));
    }

    #[cfg(unix)]
    #[test]
    fn socket_id_distinguishes_auth_and_keys() {
        let a = sample_server("web", Auth::Key);
        let b = sample_server("web", Auth::Password);
        let mut c = sample_server("web", Auth::Key);
        c.key = Some("work".into());

        assert_eq!(socket_id(&a).len(), 16);
        assert_ne!(socket_id(&a), socket_id(&b));
        assert_ne!(socket_id(&a), socket_id(&c));
    }

    #[cfg(unix)]
    #[test]
    fn control_path_skips_overly_long_paths() {
        let server = sample_server("web", Auth::Key);
        let long_base = PathBuf::from("/".to_string() + &"a".repeat(70));
        assert!(control_path_in(&long_base, &server).is_none());
    }
}
