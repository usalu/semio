//! 📊️ Spectrum grouping and the Miner check of the fatigue details (the S–N math is tested in `fatigue_math`).

use super::*;

fn row(id: &str, member: &str, category: &str, ds: f64, n: f64) -> FatigueDetail {
    FatigueDetail { id: id.into(), member_id: member.into(), detail_category: category.into(), delta_sigma_c: 0.0, delta_sigma_ed: ds, n_cycles: n, m1: 3.4, m2: 5.4 }
}

#[test]
fn rows_of_one_member_and_category_form_one_spectrum() {
    let rows = vec![row("f1", "m1", "71", 60.0e6, 2.0e5), row("f2", "m2", "71", 40.0e6, 1.0e6), row("f3", "m1", "71", 40.0e6, 1.0e6), row("f4", "m1", "56", 40.0e6, 1.0e6), row("f5", "", "71", 1.0, 1.0), row("f6", "", "71", 1.0, 1.0)];
    assert_eq!(part_1_3::spectrum_groups(&rows), vec![vec![0, 2], vec![1], vec![3], vec![4], vec![5]]);
}

fn spectrum(rows: &[FatigueDetail]) -> Vec<CheckResult> { check_fatigue_spectrum(&rows.iter().collect::<Vec<_>>(), AnnexChoice::En) }

#[test]
fn the_spectrum_check_names_the_governing_block_and_a_failing_one_offers_remedies() {
    let c = spectrum(&[row("f1", "m1", "71", 60.0e6, 2.0e5), row("f2", "m1", "71", 40.0e6, 1.0e6)]);
    assert_eq!((c.len(), c[0].id.as_str()), (1, "en1999.1-3.fat.miner.f1"));
    assert!(c[0].explanation.en.contains("governing block f1"), "{}", c[0].explanation.en);
    assert!(spectrum(&[row("f1", "m1", "71", 60.0e6, 2.0e5)]).is_empty());
    let f = &spectrum(&[row("f1", "m1", "28", 90.0e6, 2.0e6), row("f2", "m1", "28", 80.0e6, 2.0e6)])[0];
    assert!(f.utilization > 1.0 && f.remedies.len() >= 2, "{} {}", f.utilization, f.remedies.len());
}

/// 🧾 Whether a check asks for the second slope: its explanation says that the value is assumed and a remedy names the field.
fn asks_for_the_second_slope(check: &CheckResult) -> bool {
    let said = check.explanation.en.contains("not confirmed in the print of the standard") && check.explanation.de.contains("am Druck der Norm nicht bestätigt");
    let named = check.remedies.iter().any(|remedy| remedy.target.path.ends_with(".m2"));
    assert_eq!(said, named, "{}", check.id);
    named
}

#[test]
fn a_missing_second_slope_leaves_the_row_open_only_where_it_counts() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let of = |ds: f64, n: f64, m2: f64| check_fatigue(&FatigueDetail { m2, ..row("f1", "", "71", ds, n) }, None, AnnexChoice::En);
    let asked = |ds: f64, n: f64, m2: f64| of(ds, n, m2).iter().map(asks_for_the_second_slope).collect::<Vec<_>>();
    assert_eq!(asked(10.0e6, 1.0e6, 0.0), [true, false], "a range below the knee needs m2 for the damage, fewer cycles than N_D do not need it for the strength");
    assert_eq!(asked(10.0e6, 1.0e6, 5.4), [false, false]);
    assert_eq!(asked(100.0e6, 1.0e5, 0.0), [false, false], "a range above the knee needs no m2");
    let over = &of(40.0e6, 5.0e7, 0.0)[0];
    assert!(over.utilization > 1.0 && over.status == CheckStatus::UnverifiedBasis && asks_for_the_second_slope(over), "an assumed slope proves no failure either: {over:?}");
    assert_eq!(of(40.0e6, 5.0e7, 5.4)[0].status, CheckStatus::Fail);
    assert!(of(200.0e6, 5.0e7, 0.0).iter().all(|c| c.status == CheckStatus::Fail), "a range above the knee fails without m2");
    let proven = &spectrum(&[FatigueDetail { m2: 0.0, ..row("f1", "m1", "71", 400.0e6, 1.0e6) }, FatigueDetail { m2: 0.0, ..row("f2", "m1", "71", 10.0e6, 1.0e6) }])[0];
    assert!(proven.status == CheckStatus::Fail && asks_for_the_second_slope(proven), "the block above the knee alone proves the failure: {proven:?}");
}

#[test]
fn the_strengths_of_the_curve_come_from_the_registry() {
    assert_eq!(part_1_3::cycles(), part_1_3::Cycles { n_c: 2.0e6, n_d: 5.0e6, n_l: 1.0e8 });
    for id in part_1_3::category_ids() { assert_eq!(part_1_3::detail_category_delta_sigma_c(&id), Some(id.parse::<f64>().expect("a number") * 1.0e6)); }
    assert_eq!(part_1_3::detail_category_delta_sigma_c("71-weld"), Some(71.0e6));
    assert_eq!((part_1_3::detail_category_delta_sigma_c("72"), part_1_3::detail_category_delta_sigma_c("x")), (None, None));
}
