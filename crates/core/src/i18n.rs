//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// The language the interface is drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
    #[default]
    En,
    Pl,
    Zh,
}

static LOCALE: AtomicU8 = AtomicU8::new(0);

pub fn set_locale(l: Locale) {
    LOCALE.store(
        match l {
            Locale::En => 0,
            Locale::Pl => 1,
            Locale::Zh => 2,
        },
        Ordering::Relaxed,
    );
}
pub fn locale() -> Locale {
    match LOCALE.load(Ordering::Relaxed) {
        1 => Locale::Pl,
        2 => Locale::Zh,
        _ => Locale::En,
    }
}

/// Kept for the existing callers: Polish is one of the languages, not a switch of its own.
pub fn set_polish(on: bool) {
    set_locale(if on { Locale::Pl } else { Locale::En });
}
pub fn polish() -> bool {
    locale() == Locale::Pl
}
pub fn chinese() -> bool {
    locale() == Locale::Zh
}

fn pl_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}
fn zh_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("zh.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    let table = match locale() {
        Locale::En => return en,
        Locale::Pl => pl_table(),
        Locale::Zh => zh_table(),
    };
    table.get(en).copied().unwrap_or(en)
}
pub fn known(en: &str) -> bool {
    pl_table().contains_key(en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
/// Chinese has no plural forms; the word comes from the translation table.
pub fn plural(n: u64, one: &'static str, many: &'static str, pl: [&str; 3]) -> String {
    let word = match locale() {
        Locale::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Locale::Zh => tr(if n == 1 { one } else { many }),
        Locale::En => {
            if n == 1 {
                one
            } else {
                many
            }
        }
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_ZH: [&str; 12] = ["一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "十一月", "十二月"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_ZH: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const SHORT_ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

pub fn weekday(w: usize) -> &'static str {
    match locale() {
        Locale::Pl => DAYS_PL[w % 7],
        Locale::Zh => DAYS_ZH[w % 7],
        Locale::En => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match locale() {
        Locale::Pl => SHORT_PL[w % 7],
        Locale::Zh => SHORT_ZH[w % 7],
        Locale::En => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Pl => MONTHS_PL_NOM[i],
        Locale::Zh => MONTHS_ZH[i],
        Locale::En => MONTHS[i],
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `12月24日 星期四`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Locale::Zh => format!("{}月{}日 {}", d.m, d.d, weekday(d.weekday())),
        Locale::En => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_polish(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_locale(Locale::Zh);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12月24日 星期四");
        assert_eq!(weekday_short(3), "周四");
        assert_eq!(month(12), "十二月");
        assert_eq!(tr("Settings"), "设置");
        set_polish(false);
        assert_eq!(locale(), Locale::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }

    #[test]
    fn chinese_has_every_polish_entry() {
        let missing: Vec<_> = pl_table().keys().filter(|k| !zh_table().contains_key(*k)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
