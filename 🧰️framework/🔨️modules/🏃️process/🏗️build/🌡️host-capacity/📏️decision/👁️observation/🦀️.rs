//! 📏️ Single physical memory credit for observations of one known process tree.
use super::{observed, Field, Number};
use serde_json::Value;
use std::collections::HashMap;

pub(super) type Tree<'a> = (u64, u64, u64, &'a str);

pub(super) fn key(row: &Value) -> Option<Tree<'_>> {
    let proof = &row["observedTree"];
    let integer = |name| proof[name].as_u64().filter(|value| *value > 0 && *value < 1 << 53);
    let pid = integer("pid")?;
    let start = integer("startMs")?;
    let boot = integer("bootAtMs")?;
    let scope = proof["scope"].as_str()?;
    if row.has("foreign") || row["pid"].as_u64() != Some(pid)
        || row["startMs"].as_u64() != Some(start) || row["bootAtMs"].as_u64() != Some(boot)
        || proof["megabytes"].as_u64().is_none()
        || proof["megabytes"].as_u64() != row["observedMegabytes"].as_u64()
        || scope.len() != 64 || !scope.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return None;
    }
    Some((boot, pid, start, scope))
}

pub(super) fn total<'a>(
    rows: impl IntoIterator<Item = &'a Value>, fallback: impl Fn(&Value) -> Number,
) -> Number {
    let mut independent = 0.;
    let mut trees = HashMap::new();
    for row in rows {
        if let Some(tree) = key(row) {
            let peak = trees.entry(tree).or_insert(0.);
            *peak = Number::max(*peak, observed(row));
        } else {
            independent += row.optional("observedMegabytes").unwrap_or_else(|| fallback(row));
        }
    }
    independent + trees.into_values().sum::<Number>()
}

pub(super) fn credits<'a>(
    rows: impl IntoIterator<Item = &'a Value>, booking: impl Fn(&Value) -> Number,
) -> HashMap<&'a str, Number> {
    let mut trees = HashMap::<_, Vec<&Value>>::new();
    for row in rows {
        if let Some(tree) = key(row) {
            trees.entry(tree).or_default().push(row);
        }
    }
    let mut credits = HashMap::new();
    for mut group in trees.into_values().filter(|group| group.len() > 1) {
        let mut left = group.iter().map(|row| observed(row)).fold(0., Number::max);
        group.sort_by(|a,b| a.text("id").encode_utf16().cmp(b.text("id").encode_utf16()));
        for row in &group {
            let credit = left.min(booking(row));
            credits.insert(row.text("id"), credit);
            left -= credit;
        }
        *credits.get_mut(group[0].text("id")).expect("observed group") += left;
    }
    credits
}
