//! Interface language: English and Russian.
//!
//! Every text the user reads in the windows goes through [`tr`] (or the [`t!`](crate::t) macro)
//! and lives in `locales/<language>/<module>.ftl`, one file per source module. English is the
//! fallback: a message that is missing in the chosen language is shown in English, and a message
//! that is missing everywhere is shown as its key.
//!
//! The console, the CLI and the names of commands, settings and files stay English.

use std::sync::{OnceLock, PoisonError, RwLock};

use copal_core::Language;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

macro_rules! modules {
    ($($name:literal),+ $(,)?) => {
        /// The FTL files of every module, in the order they are loaded.
        pub const MODULES: &[&str] = &[$($name),+];
        const SOURCES: &[(&str, &str)] = &[$((
            include_str!(concat!("../locales/en/", $name, ".ftl")),
            include_str!(concat!("../locales/ru/", $name, ".ftl")),
        )),+];
    };
}

modules!(
    "common",
    "layout",
    "widgets",
    "hotkeys",
    "panels",
    "prep",
    "workspace",
    "resins",
    "view3d",
    "files",
    "desktop",
    "apps"
);

type Bundle = FluentBundle<FluentResource>;

fn bundle(lang: Language, english: bool) -> Bundle {
    let lang = resolve(lang);
    let id: LanguageIdentifier = if english || lang == Language::En {
        "en".parse().expect("en is a language")
    } else {
        "ru".parse().expect("ru is a language")
    };
    let mut b = Bundle::new_concurrent(vec![id]);
    // No invisible marks around the values that fill a message: the font cannot draw them.
    b.set_use_isolating(false);
    for (en, ru) in SOURCES {
        let text = if english || lang == Language::En {
            *en
        } else {
            *ru
        };
        let res = match FluentResource::try_new(text.to_string()) {
            Ok(r) => r,
            Err((r, errors)) => {
                for e in errors {
                    eprintln!("copal: locale file: {e}");
                }
                r
            }
        };
        if let Err(errors) = b.add_resource(res) {
            for e in errors {
                eprintln!("copal: locale file: {e}");
            }
        }
    }
    b
}

/// The language a setting stands for: `Auto` is the language of the system.
pub fn resolve(lang: Language) -> Language {
    match lang {
        Language::Auto => system_language(),
        other => other,
    }
}

/// Russian for a Russian system, English for everything else.
fn system_language() -> Language {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.to_ascii_lowercase();
            if value.starts_with("ru") {
                return Language::Ru;
            }
            if !value.is_empty() && value != "c" && value != "posix" {
                return Language::En;
            }
        }
    }
    Language::En
}

struct State {
    language: Language,
    bundle: Bundle,
    english: Bundle,
}

fn state() -> &'static RwLock<State> {
    static STATE: OnceLock<RwLock<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        RwLock::new(State {
            language: Language::Auto,
            bundle: bundle(Language::Auto, false),
            english: bundle(Language::En, true),
        })
    })
}

/// Switches the language. Does nothing when it is already the one in use.
pub fn set_language(lang: Language) {
    let mut st = state().write().unwrap_or_else(PoisonError::into_inner);
    if st.language == lang {
        return;
    }
    st.language = lang;
    st.bundle = bundle(lang, false);
}

/// The language in use (the setting, `Auto` included).
pub fn language() -> Language {
    state()
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .language
}

/// The message `key` in the chosen language.
pub fn tr(key: &str) -> String {
    tr_args(key, &[])
}

/// The message `key` in one language, whatever language is in use, and without places. For texts
/// that are written in several languages at once (a `.desktop` entry).
pub fn tr_in(lang: Language, key: &str) -> String {
    let lang = resolve(lang);
    if lang == resolve(language()) {
        return tr(key);
    }
    let b = bundle(lang, false);
    let mut errors = Vec::new();
    match b.get_message(key).and_then(|m| m.value()) {
        Some(pattern) => b.format_pattern(pattern, None, &mut errors).into_owned(),
        None => key.to_string(),
    }
}

/// The message `key` with its `{ $name }` places filled. Values are inserted as they are, so
/// numbers are formatted by the caller.
pub fn tr_args(key: &str, args: &[(&str, String)]) -> String {
    let st = state().read().unwrap_or_else(PoisonError::into_inner);
    let mut owned = FluentArgs::new();
    for (name, value) in args {
        owned.set(*name, FluentValue::from(value.clone()));
    }
    let fargs = if args.is_empty() { None } else { Some(&owned) };
    let mut errors = Vec::new();
    for b in [&st.bundle, &st.english] {
        if let Some(pattern) = b.get_message(key).and_then(|m| m.value()) {
            return b.format_pattern(pattern, fargs, &mut errors).into_owned();
        }
    }
    key.to_string()
}

/// The message `key` in the chosen language.
///
/// ```ignore
/// t!("supports")                                   // a message without places
/// t!("layer-of", "n" => n, "total" => total)       // { $n } and { $total } are filled
/// ```
#[macro_export]
macro_rules! t {
    ($key:expr) => {
        $crate::i18n::tr($key)
    };
    ($key:expr, $($name:literal => $value:expr),+ $(,)?) => {
        $crate::i18n::tr_args($key, &[$(($name, ($value).to_string())),+])
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The ids of a locale file: lines that start at the left with `id = `.
    fn ids(text: &str) -> BTreeSet<String> {
        text.lines()
            .filter_map(|line| {
                let (id, _) = line.split_once(" = ")?;
                let ok = id.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                    && id
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
                ok.then(|| id.to_string())
            })
            .collect()
    }

    /// The source files that ask for messages by name.
    const CODE: &[(&str, &str)] = &[
        ("camera.rs", include_str!("camera.rs")),
        ("crystal.rs", include_str!("crystal.rs")),
        ("desktop.rs", include_str!("desktop.rs")),
        ("files.rs", include_str!("files.rs")),
        ("gizmo.rs", include_str!("gizmo.rs")),
        ("hotkeys.rs", include_str!("hotkeys.rs")),
        ("layout.rs", include_str!("layout.rs")),
        ("panels.rs", include_str!("panels.rs")),
        ("prep.rs", include_str!("prep.rs")),
        ("render.rs", include_str!("render.rs")),
        ("resins.rs", include_str!("resins.rs")),
        ("view3d.rs", include_str!("view3d.rs")),
        ("widgets.rs", include_str!("widgets.rs")),
        ("workspace.rs", include_str!("workspace.rs")),
        (
            "apps/copal/src/main.rs",
            include_str!("../../../apps/copal/src/main.rs"),
        ),
        (
            "apps/copal-lite/src/main.rs",
            include_str!("../../../apps/copal-lite/src/main.rs"),
        ),
    ];

    /// The ids a source file asks for by name: `t!("id")`, `tr("id")` and `tr_in(lang, "id")`.
    /// Ids made at run time (`tr(&format!("hotkey-{id}"))`) hold a `{` and are left out.
    fn used_ids(text: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for needle in ["t!(", "tr(", "tr_in("] {
            let mut from = 0;
            while let Some(at) = text[from..].find(needle) {
                let at = from + at;
                from = at + needle.len();
                // `as_str("…")` ends like `tr("…")`: only a call of its own counts.
                if text[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
                {
                    continue;
                }
                let Some(close) = text[from..].find(')') else {
                    break;
                };
                let call = text[from..from + close].trim_start();
                // The id is the first argument, and the second one of `tr_in(language, "id")`.
                let quoted = if needle == "tr_in(" {
                    let Some(open) = call.find('"') else {
                        continue;
                    };
                    &call[open..]
                } else if call.starts_with('"') {
                    call
                } else {
                    continue;
                };
                let Some(end) = quoted[1..].find('"') else {
                    continue;
                };
                let id = &quoted[1..1 + end];
                if !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                {
                    out.insert(id.to_string());
                }
            }
        }
        out
    }

    #[test]
    fn every_id_the_code_asks_for_has_a_message() {
        let mut known: BTreeSet<String> = BTreeSet::new();
        for (en, _) in SOURCES {
            known.extend(ids(en));
        }
        let mut missing = Vec::new();
        for (file, text) in CODE {
            for id in used_ids(text) {
                if !known.contains(&id) {
                    missing.push(format!("{file}: {id}"));
                }
            }
        }
        assert!(missing.is_empty(), "no message for {missing:?}");
    }

    #[test]
    fn every_locale_file_loads_without_errors() {
        for (i, (en, ru)) in SOURCES.iter().enumerate() {
            let name = MODULES[i];
            assert!(
                FluentResource::try_new(en.to_string()).is_ok(),
                "en/{name}.ftl"
            );
            assert!(
                FluentResource::try_new(ru.to_string()).is_ok(),
                "ru/{name}.ftl"
            );
        }
    }

    #[test]
    fn russian_has_every_english_message() {
        for (i, (en, ru)) in SOURCES.iter().enumerate() {
            let name = MODULES[i];
            let (en, ru) = (ids(en), ids(ru));
            let missing: Vec<_> = en.difference(&ru).collect();
            let extra: Vec<_> = ru.difference(&en).collect();
            assert!(missing.is_empty(), "ru/{name}.ftl lacks {missing:?}");
            assert!(
                extra.is_empty(),
                "ru/{name}.ftl has {extra:?} that en lacks"
            );
        }
    }

    /// One test for the global language, so nothing else switches it meanwhile.
    #[test]
    fn language_switches_and_falls_back() {
        set_language(Language::En);
        assert_eq!(language(), Language::En);
        assert_eq!(tr("console"), "Console");
        // No such message anywhere: the key itself is shown.
        assert_eq!(tr("no-such-message"), "no-such-message");
        set_language(Language::Ru);
        assert_eq!(tr("console"), "Консоль");
        // Places are filled with the text as given: no thousands separators, no rounding.
        assert_eq!(
            tr_args(
                "test-layer-of",
                &[("n", "3".into()), ("total", "1234".into())]
            ),
            "Слой 3 из 1234"
        );
        set_language(Language::En);
        // A place without a value stays visible as it is written in the file.
        assert_eq!(
            tr_args("test-layer-of", &[("n", "3".into())]),
            "Layer 3 of {$total}"
        );
        set_language(Language::Auto);
    }
}
