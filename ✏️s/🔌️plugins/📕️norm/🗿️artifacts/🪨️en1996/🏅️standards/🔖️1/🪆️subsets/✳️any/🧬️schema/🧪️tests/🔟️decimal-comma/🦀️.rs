//! 🔟️ The decimal sign of the bilingual texts: a comma in German, a point in English. Shared by the tests of the catalogue, the report and the scene.

/// 🔎️ The numbers of `text` written with the decimal sign `sign`; clause and table numbers such as `6.1.3`, `(EN 1996-1-1, 3.4)`, the list `EN 1996-1-1 3.4, 6.8`, `§4.5` and `Tabelle 8.1` are no decimals.
pub fn decimals(text: &str, sign: char) -> Vec<String> {
    let words: Vec<&str> = text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | ',' | '-' | '_' | '§'))).filter(|word| !word.is_empty()).collect();
    let digits = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    let cites = |word: &str| {
        let word = word.trim_end_matches(',');
        matches!(word, "Tabelle" | "Tabellen" | "Table" | "Tables" | "NA") || word.starts_with("199") && word.split('-').all(digits)
    };
    let single = |at: usize| at > 0 && cites(words[at - 1]);
    let cited = |at: usize| single(at) || at > 1 && single(at - 1) && words[at - 1].ends_with(',') && !words[at].starts_with('0') || at > 2 && matches!(words[at - 1], "und" | "and") && words[at - 2].contains('.') && single(at - 2);
    let decimal = |word: &str| {
        let word = word.trim_matches(['.', ',']).trim_start_matches('-');
        word.split_once(sign).is_some_and(|(whole, rest)| digits(whole) && digits(rest.split('e').next().unwrap_or_default()))
    };
    words.iter().enumerate().filter(|(at, word)| decimal(word) && !cited(*at)).map(|(_, word)| (*word).to_owned()).collect()
}

/// ⚖️ What is wrong with the decimal signs of one bilingual text, `None` when both languages are right.
pub fn misprint(what: &str, en: &str, de: &str) -> Option<String> {
    let (german, english) = (decimals(de, '.'), decimals(en, ','));
    (!german.is_empty() || !english.is_empty()).then(|| format!("{what}: German {german:?} in {de:?}, English {english:?} in {en:?}"))
}

#[test]
fn a_decimal_is_told_from_a_clause_number() {
    assert_eq!(decimals("Ausmitte 0.365 m, h/t = 20.0; -1.5, 1.2e3 und 5.4.", '.'), ["0.365", "20.0", "-1.5,", "1.2e3", "5.4."]);
    assert_eq!(decimals("Tabelle 8.1 der EN 1996-1-1 8.6 (EN 1996-1-1, 3.4 und 6.8), §6.1.3, §4.5, ndp.en1996.m03, 0,365 m.", '.'), [""; 0]);
    assert_eq!(decimals("Bemessungsfall EN 1996-1-1 3.4, 6.8: 3,00 x 0.30 m; EN 1996-1-1 3.4, 0.35 m; EN 1996-1-1 6.1.3: 2.5 m.", '.'), ["0.30", "0.35", "2.5"]);
    assert!(misprint("both right", "e = 1.5 m.", "e = 1,5 m.").is_none());
    assert!(misprint("German point", "e = 1.5 m.", "e = 1.5 m.").is_some() && misprint("English comma", "e = 1,5 m.", "e = 1,5 m.").is_some());
}
