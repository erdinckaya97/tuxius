mod ar;
mod de;
mod en;
mod es;
mod fr;
mod hi;
mod ja;
mod nl;
mod pt;
mod ru;
mod tr;
mod zh;

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Tr,
    Ru,
    Ar,
    Ja,
    Zh,
    Hi,
    De,
    Es,
    Fr,
    Nl,
    Pt,
}

pub const ALL: [Lang; 12] = [
    Lang::En, // English
    Lang::Tr, // Türkçe
    Lang::Ru, // Русский
    Lang::Ar, // العربية
    Lang::Ja, // 日本語
    Lang::Zh, // 中文
    Lang::Hi, // हिन्दी
    Lang::De, // Deutsch
    Lang::Es, // Español
    Lang::Fr, // Français
    Lang::Nl, // Nederlands
    Lang::Pt, // Português
];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Tr => "tr",
            Lang::Ru => "ru",
            Lang::Ar => "ar",
            Lang::Ja => "ja",
            Lang::Zh => "zh",
            Lang::Hi => "hi",
            Lang::De => "de",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::Nl => "nl",
            Lang::Pt => "pt",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Tr => "Türkçe",
            Lang::Ru => "Русский",
            Lang::Ar => "العربية",
            Lang::Ja => "日本語",
            Lang::Zh => "中文",
            Lang::Hi => "हिन्दी",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::Nl => "Nederlands",
            Lang::Pt => "Português",
        }
    }

    /// Accepts codes and locale strings like `tr`, `ru_RU.UTF-8` or `en-US`.
    pub fn parse(input: &str) -> Option<Lang> {
        let code: String = input
            .trim()
            .chars()
            .take(2)
            .collect::<String>()
            .to_lowercase();
        ALL.into_iter().find(|l| l.code() == code)
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    ALL[CURRENT.load(Ordering::Relaxed) as usize]
}

/// `TUXIUS_LANG`, then the saved choice, then the system locale, then English.
pub fn detect(saved: Option<&str>) -> Lang {
    if let Some(lang) = std::env::var("TUXIUS_LANG")
        .ok()
        .as_deref()
        .and_then(Lang::parse)
    {
        return lang;
    }
    if let Some(lang) = saved.and_then(Lang::parse) {
        return lang;
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(var)
            && !value.is_empty()
        {
            return Lang::parse(&value).unwrap_or(Lang::En);
        }
    }
    sys_locale::get_locale()
        .and_then(|locale| Lang::parse(&locale))
        .unwrap_or(Lang::En)
}

fn texts(lang: Lang) -> &'static Texts {
    match lang {
        Lang::En => &en::TEXTS,
        Lang::Tr => &tr::TEXTS,
        Lang::Ru => &ru::TEXTS,
        Lang::Ar => &ar::TEXTS,
        Lang::Ja => &ja::TEXTS,
        Lang::Zh => &zh::TEXTS,
        Lang::Hi => &hi::TEXTS,
        Lang::De => &de::TEXTS,
        Lang::Es => &es::TEXTS,
        Lang::Fr => &fr::TEXTS,
        Lang::Nl => &nl::TEXTS,
        Lang::Pt => &pt::TEXTS,
    }
}

pub fn t() -> &'static Texts {
    texts(current())
}

/// Replaces each `{}` in `template` with the next argument.
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut args = args.iter();
    let mut rest = template;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        out.push_str(args.next().copied().unwrap_or(""));
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

pub struct Texts {
    pub tagline: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
    pub yes_no_default_yes: &'static str,
    pub yes_no_default_no: &'static str,
    pub yes_words: &'static [&'static str],
    pub no_words: &'static [&'static str],
    pub yes_no_error: &'static str,

    pub name_empty: &'static str,
    pub name_spaces: &'static str,
    pub name_taken: &'static str,
    pub p_name: &'static str,
    pub ph_name: &'static str,
    pub help_name: &'static str,
    pub p_host: &'static str,
    pub ph_host: &'static str,
    pub help_host: &'static str,
    pub host_empty: &'static str,
    pub bad_destination: &'static str,
    pub keychain_failed: &'static str,
    pub p_user: &'static str,
    pub p_port: &'static str,
    pub help_port: &'static str,
    pub port_error: &'static str,
    pub p_password: &'static str,

    pub p_method: &'static str,
    pub m_install: &'static str,
    pub m_existing: &'static str,
    pub m_password: &'static str,
    pub method_help: &'static str,
    pub installing: &'static str,
    pub key_installed: &'static str,
    pub install_failed: &'static str,
    pub fallback_q: &'static str,
    pub not_saved: &'static str,
    pub checking_key: &'static str,
    pub key_works: &'static str,
    pub key_not_accepted: &'static str,
    pub install_q: &'static str,
    pub pw_once: &'static str,
    pub pw_saved: &'static str,
    pub checking_login: &'static str,
    pub login_failed: &'static str,
    pub session_closed: &'static str,
    pub session_failed: &'static str,
    pub save_anyway: &'static str,
    pub login_works: &'static str,
    pub saved: &'static str,

    pub no_servers_err: &'static str,
    pub no_server_named: &'static str,
    pub ambiguous: &'static str,
    pub connect_to: &'static str,
    pub edit_which: &'static str,
    pub change_login: &'static str,
    pub currently: &'static str,
    pub updated: &'static str,
    pub remove_which: &'static str,
    pub remove_q: &'static str,
    pub revoke_q: &'static str,
    pub revoke_help: &'static str,
    pub removing_key: &'static str,
    pub key_removed_server: &'static str,
    pub revoke_failed: &'static str,
    pub removed: &'static str,
    pub list_empty: &'static str,
    pub col_name: &'static str,
    pub col_address: &'static str,
    pub col_auth: &'static str,
    pub col_type: &'static str,
    pub col_fingerprint: &'static str,
    pub col_used_by: &'static str,
    pub auth_password: &'static str,
    pub auth_key: &'static str,

    pub p_key_name: &'static str,
    pub ph_key_name: &'static str,
    pub p_key_file: &'static str,
    pub help_key_file: &'static str,
    pub file_not_found: &'static str,
    pub key_chars: &'static str,
    pub key_pub_suffix: &'static str,
    pub key_exists: &'static str,
    pub not_private_key: &'static str,
    pub no_key_named: &'static str,
    pub key_missing: &'static str,
    pub key_login_failed: &'static str,
    pub imported: &'static str,
    pub generated: &'static str,
    pub pubkey_hint: &'static str,
    pub unused: &'static str,
    pub one_server: &'static str,
    pub n_servers: &'static str,
    pub import_item: &'static str,
    pub generate_item: &'static str,
    pub which_key: &'static str,
    pub no_keys_err: &'static str,
    pub keys_empty: &'static str,
    pub add_key: &'static str,
    pub import_opt: &'static str,
    pub generate_opt: &'static str,
    pub show_which: &'static str,
    pub remove_key_which: &'static str,
    pub key_in_use: &'static str,
    pub delete_key_q: &'static str,
    pub deleted_key: &'static str,
    pub keys_title: &'static str,
    pub key_title: &'static str,
    pub show_pub: &'static str,
    pub delete_key: &'static str,
    pub back: &'static str,

    pub help_pick: &'static str,
    pub help_cancel: &'static str,
    pub help_back: &'static str,
    pub help_menu: &'static str,
    pub menu_add: &'static str,
    pub menu_edit: &'static str,
    pub menu_reorder: &'static str,
    pub menu_remove: &'static str,
    pub menu_keys: &'static str,
    pub menu_lang: &'static str,
    pub menu_quit: &'static str,
    pub reorder_which: &'static str,
    pub reorder_to: &'static str,
    pub reorder_current: &'static str,
    pub reorder_reset: &'static str,
    pub reorder_moved: &'static str,
    pub reorder_reset_done: &'static str,
    pub reorder_few: &'static str,
    pub reorder_bad_pos: &'static str,
    pub first_server: &'static str,
    pub p_lang: &'static str,
    pub lang_set: &'static str,

    pub update_available: &'static str,
    pub update_checking: &'static str,
    pub update_downloading: &'static str,
    pub update_done: &'static str,
    pub update_current: &'static str,
    pub update_ahead: &'static str,
    #[cfg_attr(windows, allow(dead_code))] // only the Unix updater asks for sudo
    pub update_sudo: &'static str,
    pub update_failed: &'static str,
    pub update_no_curl: &'static str,

    pub menu_sync: &'static str,
    pub sync_where: &'static str,
    pub sync_icloud: &'static str,
    pub sync_folder: &'static str,
    pub sync_address: &'static str,
    pub sync_now: &'static str,
    pub sync_change: &'static str,
    pub sync_replace_q: &'static str,
    pub sync_folder_q: &'static str,
    pub sync_folder_ph: &'static str,
    pub sync_folder_help: &'static str,
    pub sync_bad_folder: &'static str,
    pub sync_url_q: &'static str,
    pub sync_url_ph: &'static str,
    pub sync_url_help: &'static str,
    pub sync_vault_note: &'static str,
    pub sync_user_q: &'static str,
    pub sync_cloud_pw: &'static str,
    pub sync_cloud_pw_help: &'static str,
    pub sync_phrase_q: &'static str,
    pub sync_phrase_help: &'static str,
    pub sync_phrase_short: &'static str,
    pub sync_phrase_mismatch: &'static str,
    pub sync_working: &'static str,
    pub sync_done: &'static str,
    pub sync_ready: &'static str,
    pub sync_failed: &'static str,
    pub sync_no_curl: &'static str,
    pub sync_bad_url: &'static str,
    pub sync_decrypt: &'static str,
    pub sync_login: &'static str,
    pub sync_off: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_locales() {
        assert_eq!(Lang::parse("tr_TR.UTF-8"), Some(Lang::Tr));
        assert_eq!(Lang::parse("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::parse("EN"), Some(Lang::En));
        assert_eq!(Lang::parse("de_DE"), Some(Lang::De));
        assert_eq!(Lang::parse("zh_CN.UTF-8"), Some(Lang::Zh));
        assert_eq!(Lang::parse("pt-BR"), Some(Lang::Pt));
        assert_eq!(Lang::parse("sv_SE"), None);
        assert_eq!(Lang::parse("C"), None);
    }

    #[test]
    fn fills_placeholders() {
        assert_eq!(fill("{} and {}", &["a", "b"]), "a and b");
        assert_eq!(fill("no args", &[]), "no args");
        assert_eq!(fill("{} {}", &["x"]), "x ");
    }

    #[test]
    fn templates_have_matching_placeholders() {
        let count = |s: &str| s.matches("{}").count();
        let pairs = |t: &'static Texts| {
            [
                t.name_taken,
                t.help_port,
                t.installing,
                t.install_failed,
                t.checking_key,
                t.key_not_accepted,
                t.checking_login,
                t.login_failed,
                t.session_closed,
                t.session_failed,
                t.saved,
                t.no_server_named,
                t.ambiguous,
                t.currently,
                t.updated,
                t.remove_q,
                t.removing_key,
                t.revoke_failed,
                t.removed,
                t.list_empty,
                t.key_exists,
                t.not_private_key,
                t.no_key_named,
                t.key_missing,
                t.imported,
                t.generated,
                t.n_servers,
                t.keys_empty,
                t.key_in_use,
                t.delete_key_q,
                t.deleted_key,
                t.key_title,
                t.reorder_to,
                t.reorder_moved,
                t.reorder_bad_pos,
                t.lang_set,
                t.update_available,
                t.update_downloading,
                t.update_done,
                t.update_current,
                t.update_ahead,
                t.update_sudo,
                t.sync_bad_folder,
                t.sync_ready,
                t.sync_failed,
            ]
        };
        let en = pairs(&en::TEXTS);
        for &lang in &ALL[1..] {
            for (a, b) in en.iter().zip(pairs(texts(lang)).iter()) {
                assert_eq!(
                    count(a),
                    count(b),
                    "placeholder mismatch ({}): {a:?} vs {b:?}",
                    lang.code()
                );
            }
        }
    }
}
