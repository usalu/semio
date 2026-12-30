//! 📶️ No entry, however extreme, gives a utilisation that is negative or not finite, because such a row would count as met.

use super::*;
use semio_framework_value::{DslValue, FromValue, ToValue};

/// 🔢️ The values every number is set to: far below zero, just below it, zero, the smallest and very large amounts.
const EXTREMES: [f64; 8] = [-1e300, -1.5, -1e-6, 0.0, 5e-324, 1e-6, 1e6, 1e300];

fn numbers(value: &DslValue) -> usize {
    match value {
        DslValue::Object(fields) => fields.iter().map(|(_, held)| numbers(held)).sum(),
        DslValue::Array(rows) => rows.iter().map(numbers).sum(),
        DslValue::Number(_) => 1,
        _ => 0,
    }
}

fn set(value: &mut DslValue, at: &mut usize, number: f64) -> bool {
    match value {
        DslValue::Object(fields) => fields.iter_mut().any(|(_, held)| set(held, at, number)),
        DslValue::Array(rows) => rows.iter_mut().any(|held| set(held, at, number)),
        DslValue::Number(_) if *at > 0 => {
            *at -= 1;
            false
        }
        DslValue::Number(_) => {
            *value = if number.fract() == 0.0 && (0.0..=1e6).contains(&number) { DslValue::uint(number as u64) } else { DslValue::float(number) };
            true
        }
        _ => false,
    }
}

fn faults(document: &Vdi3805Snapshot, name: &str, found: &mut BTreeSet<String>) {
    for check in evaluate(document).checks {
        let all = std::iter::once(check.utilization).chain(check.stations.iter().map(|station| station.utilization));
        if all.into_iter().any(|ratio| !ratio.is_finite() || ratio < 0.0) {
            found.insert(format!("{name}: {} {} {:?}", check.id, check.utilization, check.status));
        }
    }
}

#[test]
fn no_extreme_entry_gives_a_negative_or_endless_utilisation() {
    let (mut found, mut read) = (BTreeSet::new(), 0);
    for sheet in ASSESSED_BLATT_SHEETS.iter().copied() {
        let base = conforming_blatt_dataset(sheet).to_value();
        for at in 0..numbers(&base) {
            for number in EXTREMES {
                let (mut tree, mut left) = (base.clone(), at);
                set(&mut tree, &mut left, number);
                if let Ok(document) = Vdi3805Snapshot::from_value(tree) {
                    read += 1;
                    faults(&document, &format!("sheet {sheet}, number {at} = {number}"), &mut found);
                }
            }
        }
    }
    assert!(read > 500, "{read} documents");
    assert!(found.is_empty(), "{found:#?}");
}

/// 💧️ A negative kvs beside a curve that hardly rises above 0 lies inside the band around kvs, but contradicts physics: the row fails.
#[test]
fn a_negative_kvs_never_matches_a_curve() {
    let mut document = Vdi3805Snapshot::default();
    let SheetAttributes::ValveHeating(valve) = &mut document.catalog.products[0].configuration.attributes else { panic!("a valve") };
    valve.kvs_m3_s = -0.001 / 3600.0;
    document.curves.get_mut("curve-kvs").expect("the curve").points[1].y = 0.01;
    let report = evaluate(&document);
    let row = report.checks.iter().find(|check| check.id == "vdi3805.2.curve.kvsMatch.VLV-50-001.curve-kvs").expect("the row");
    assert_eq!((row.status, row.utilization), (CheckStatus::Fail, 1.0));
}
