use super::bounded_nesting;

fn json(text: &str) -> bool {
    bounded_nesting(text.as_bytes(), b'"', Some(b'\\'), 2).is_ok()
}

fn part21(text: &str) -> bool {
    bounded_nesting(text.as_bytes(), b'\'', None, 2).is_ok()
}

#[test]
fn only_open_brackets_outside_strings_count() {
    assert!(json("[{}][{}][{}]"));
    assert!(!json("[[["));
    assert!(json(r#"["[[[[\"[[[["]"#));
    assert!(!json(r#"["\\",[["#));
    assert!(json("]]]][["));
    assert!(json(""));
}

#[test]
fn part21_doubles_quotes_and_skips_comments() {
    assert!(part21("A('it''s ((((',(1))"));
    assert!(!part21("A('it''s',((1)))"));
    assert!(part21("/* don't (((( */ A((1))"));
    assert!(!part21("/* don't */ A(((1)))"));
    assert!(part21("/* open (((("));
}

#[test]
fn a_million_levels_are_refused() {
    assert!(bounded_nesting("(".repeat(1_000_000).as_bytes(), b'\'', None, 256).is_err());
}
