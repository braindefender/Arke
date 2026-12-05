//! Singular and plural forms for counted messages ("1 item", "2 items").
//!
//! A counted message has the locale keys `<key>_one` and `<key>_other`, and the Slavic languages
//! a `<key>_few` as well (1 файл, 2 файла, 5 файлов). English needs one and other; Chinese has no
//! plural forms, so both keys carry the same text there. Use [`tn!`] instead of `t!` for these
//! keys so the form always follows the number shown.

use rust_i18n::locale;

/// The plural form of `count` in `locale`: `one`, `few` or `other`.
///
/// The Slavic languages take three forms (ru: one is 1, 21, 31… but not 11; few is 2–4, 22–24…
/// but not 12–14; other everything else); the others have one for exactly one and other for
/// everything else, zero included, as in "0 items".
fn form(locale: &str, count: usize) -> &'static str {
    if locale.starts_with("ru") {
        let (last, tens) = (count % 10, count % 100);
        if last == 1 && tens != 11 {
            "one"
        } else if (2..=4).contains(&last) && !(12..=14).contains(&tens) {
            "few"
        } else {
            "other"
        }
    } else if count == 1 {
        "one"
    } else {
        "other"
    }
}

/// Locale key for `count` in the UI language: `<key>_one`, `_few` or `_other`.
pub(crate) fn plural_key(key: &str, count: usize) -> String {
    format!("{key}_{}", form(&locale(), count))
}

/// `t!` for a counted message: picks `<key>_one`, `_few` or `_other` by `count` (a `usize`) and
/// passes it, with digit grouping, as `%{count}`. Other `name = value` arguments are passed
/// through.
///
/// `tn!("extract.done", n)` reads `extract.done_one`, `extract.done_few` or `extract.done_other`.
macro_rules! tn {
    ($key:literal, $count:expr $(, $name:ident = $value:expr)* $(,)?) => {{
        let count: usize = $count;
        rust_i18n::t!(
            crate::plural::plural_key($key, count),
            count = arke_core::format::format_count(count)
            $(, $name = $value)*
        )
    }};
}

#[cfg(test)]
mod tests {

    use super::form;

    #[test]
    fn one_is_singular_and_everything_else_plural() {
        assert_eq!(form("en", 0), "other");
        assert_eq!(form("en", 1), "one");
        assert_eq!(form("en", 2), "other");
        assert_eq!(form("en", 21), "other");
        // The Slavic three: 1 файл, 2 файла, 5 файлов, 11 файлов, 21 файл.
        assert_eq!(form("ru", 1), "one");
        assert_eq!(form("ru", 2), "few");
        assert_eq!(form("ru", 4), "few");
        assert_eq!(form("ru", 5), "other");
        assert_eq!(form("ru", 11), "other");
        assert_eq!(form("ru", 12), "other");
        assert_eq!(form("ru", 21), "one");
        assert_eq!(form("ru", 22), "few");
        assert_eq!(form("ru", 101), "one");
        assert_eq!(form("ru", 111), "other");
    }

    #[test]
    fn english_reads_naturally_and_chinese_is_unchanged() {
        let en = |n: usize| tn!("extract.done", n, locale = "en").into_owned();
        assert_eq!(en(1), "Extracted 1 file");
        assert_eq!(en(2), "Extracted 2 files");
        assert_eq!(en(0), "Extracted 0 files");
        assert_eq!(en(1234), "Extracted 1,234 files");
        let zh = |n: usize| tn!("extract.done", n, locale = "zh-TW").into_owned();
        assert_eq!(zh(1), "已解壓縮 1 個檔案");
        assert_eq!(zh(3), "已解壓縮 3 個檔案");
        // Extra arguments are passed through.
        let compressed = tn!("compress.done", 1, name = "a.zip", locale = "en");
        assert_eq!(compressed, "Compressed 1 file into “a.zip”");
    }
}
