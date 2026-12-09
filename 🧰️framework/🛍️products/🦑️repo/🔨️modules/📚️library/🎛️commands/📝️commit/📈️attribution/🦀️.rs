//! 📈️ Bundle attribution: every changed path belongs to exactly one bundle and every metric sums up from days to bundles to the range.

use super::bundle_model::{Bundle, Delta};
use super::dates::extract_from_commit;
use super::git::Git;
use super::labels::normalize_bundle_scope_label;
use super::metrics::deltas::{accumulate_range_uloc, accumulate_uloc_by_row, paths_from_numstat_row, range_numstat, size_deltas_with, size_lookup, sum_lang_deltas, Row};
use super::metrics::format::{format_bundle_metric_suffixes, Kind};
use super::metrics::path_rules::should_skip_path;
use super::metrics::scan::{MetricsRunner, Progress};
use super::metrics::summary::{build_commit_metrics_for_range, delta_sums_equal, CommitMetrics, sum_lang_metrics, validate_commit_metrics_delta_sum};
use super::path_prefixes::{build_bundle_path_prefix_sets, resolve_bundle_indices_for_numstat_row};
use super::texts::{plain, refuse, Outcome};
use std::collections::BTreeMap;

/// 📅️ Per bundle, the delta of every day.
pub type DayDeltas = Vec<BTreeMap<String, Delta>>;

/// 🎁️ Bundle totals and the range total of one metric kind.
#[derive(Debug, Clone, Default)]
pub struct Partition {
    pub bundle_totals: Vec<Delta>,
    pub range_total: Delta,
}

/// 🧮️ Everything the attribution derives from a revision range and a bundle body.
#[derive(Debug, Clone)]
pub struct Attribution {
    pub prefix_sets: Vec<Vec<String>>,
    pub uloc: Partition,
    pub size: Partition,
    pub uloc_days: DayDeltas,
    pub size_days: DayDeltas,
}

/// 🟰️ The brief `➕️a✏️e➖️r🟰️t` rendering of a sum.
pub fn format_git_delta_sum_brief(d: &Delta) -> String {
    format!("➕\u{FE0F}{}✏\u{FE0F}{}➖\u{FE0F}{}🟰\u{FE0F}{}", d.added, d.edited, d.removed, d.total())
}

/// 🔖️ The bundle header line with inline metrics.
pub fn format_bundle_header_line(label: &str, uloc_total: &Delta, size_total: &Delta, uloc_bloc: i64, size_bloc: i64) -> String {
    format!("{}{}", normalize_bundle_scope_label(label), format_bundle_metric_suffixes(uloc_total, size_total, uloc_bloc, size_bloc))
}

/// 📈️ The total uloc delta of a range.
pub fn range_git_delta_total(git: &Git, base: &str, head: &str) -> Outcome<Delta> {
    Ok(sum_lang_deltas(&accumulate_range_uloc(git, base, head, None)?))
}

/// 🔃️ Orders bundles by descending 🟰️ of their assigned path diffs.
pub fn sort_commit_bundles_by_edit_total(git: &Git, base: &str, head: &str, bundles: &[Bundle]) -> Outcome<Vec<Bundle>> {
    let prefix_sets = build_bundle_path_prefix_sets(git, base, head, bundles);
    let mut ranked = Vec::new();
    for (bundle, prefixes) in bundles.iter().zip(&prefix_sets) {
        ranked.push((bundle.clone(), sum_lang_deltas(&accumulate_range_uloc(git, base, head, Some(prefixes))?).total()));
    }
    ranked.sort_by_key(|(_, total)| std::cmp::Reverse(*total));
    Ok(ranked.into_iter().map(|(bundle, _)| bundle).collect())
}

fn owner(row: &Row, bundles: &[Bundle], prefix_sets: &[Vec<String>]) -> Outcome<usize> {
    let owners = resolve_bundle_indices_for_numstat_row(&row.path, prefix_sets, bundles);
    match owners.as_slice() {
        [] => Err(refuse("failed", "attribution.changed-path-is-not-attributed", &[("path", row.path.clone())])),
        [one] => Ok(*one),
        many => Err(refuse("failed", "attribution.changed-path-matches-multiple-bundles", &[("names", many.iter().map(|i| bundles[*i].label.clone()).collect::<Vec<_>>().join(", ")), ("path", row.path.clone())])),
    }
}

fn counted(row: &Row) -> bool {
    let paths = paths_from_numstat_row(&row.path);
    !paths.is_empty() && !paths.iter().all(|p| should_skip_path(p))
}

fn partition(git: &Git, base: &str, head: &str, bundles: &[Bundle], prefix_sets: &[Vec<String>], uloc: bool) -> Outcome<Partition> {
    let mut out = Partition { bundle_totals: vec![Delta::default(); bundles.len()], range_total: Delta::default() };
    let rows = range_numstat(git, base, head);
    let by_row = if uloc { Some(accumulate_uloc_by_row(git, &rows, base, head, None)?) } else { None };
    let sizes = if uloc { BTreeMap::new() } else { size_lookup(git, &rows.iter().flat_map(|row| paths_from_numstat_row(&row.path)).filter(|p| !should_skip_path(p)).collect::<Vec<_>>(), base, head) };
    for (index, row) in rows.iter().enumerate() {
        git.check()?;
        if !counted(row) { continue; }
        let chunk = match &by_row {
            Some(deltas) => sum_lang_deltas(&deltas[index]),
            None => sum_lang_deltas(&size_deltas_with(&sizes, &[row.path.clone()], base, head, None)),
        };
        if chunk.total() == 0 { continue; }
        out.range_total = out.range_total.plus(&chunk);
        let bi = owner(row, bundles, prefix_sets)?;
        out.bundle_totals[bi] = out.bundle_totals[bi].plus(&chunk);
    }
    Ok(out)
}

fn day_deltas(git: &Git, base: &str, head: &str, bundles: &[Bundle], prefix_sets: &[Vec<String>], progress: Option<&Progress>) -> Outcome<(DayDeltas, DayDeltas)> {
    let mut uloc: DayDeltas = vec![BTreeMap::new(); bundles.len()];
    let mut size: DayDeltas = vec![BTreeMap::new(); bundles.len()];
    let listed = git.git(&["rev-list", "--reverse", &format!("{base}..{head}")]);
    let shas: Vec<&str> = if listed.ok { listed.out.split('\n').filter(|sha| !sha.is_empty()).collect() } else { Vec::new() };
    for (position, sha) in shas.iter().enumerate() {
        git.check()?;
        if let Some(report) = progress { report("commits", position, shas.len()); }
        let parent = format!("{sha}^");
        let meta = git.raw(&["log", "-1", "--format=%s%x00%B", sha], None);
        let text = String::from_utf8_lossy(&meta.stdout).into_owned();
        let (subject, body) = text.split_once('\0').unwrap_or((&text, ""));
        let Some(date_line) = extract_from_commit(subject.trim(), body.trim()) else { continue };
        let rows = range_numstat(git, &parent, sha);
        let by_row = accumulate_uloc_by_row(git, &rows, &parent, sha, None)?;
        let paths: Vec<String> = rows.iter().flat_map(|row| paths_from_numstat_row(&row.path)).filter(|p| !should_skip_path(p)).collect();
        let sizes = size_lookup(git, &paths, &parent, sha);
        for (index, row) in rows.iter().enumerate() {
            if !counted(row) { continue; }
            let bi = owner(row, bundles, prefix_sets)?;
            for (chunk, target) in [(sum_lang_deltas(&by_row[index]), &mut uloc), (sum_lang_deltas(&size_deltas_with(&sizes, &paths_from_numstat_row(&row.path), &parent, sha, None)), &mut size)] {
                if chunk.total() == 0 { continue; }
                let slot = target[bi].entry(date_line.clone()).or_default();
                *slot = slot.plus(&chunk);
            }
        }
    }
    if let Some(report) = progress { report("commits", shas.len(), shas.len()); }
    Ok((uloc, size))
}

/// 🧮️ Derives the partitions and the per-day deltas of a bundle body.
pub fn attribute(git: &Git, base: &str, head: &str, bundles: &[Bundle], progress: Option<&Progress>) -> Outcome<Attribution> {
    let prefix_sets = build_bundle_path_prefix_sets(git, base, head, bundles);
    let uloc = partition(git, base, head, bundles, &prefix_sets, true)?;
    let size = partition(git, base, head, bundles, &prefix_sets, false)?;
    let (uloc_days, size_days) = day_deltas(git, base, head, bundles, &prefix_sets, progress)?;
    Ok(Attribution { prefix_sets, uloc, size, uloc_days, size_days })
}

/// ⚖️ Every listed day must carry its changes and, when additive, sum to the bundle total.
pub fn validate_bundle_day_deltas_attribution(bundles: &[Bundle], days: &DayDeltas, totals: &[Delta], kind: Kind, additive: bool) -> Outcome<()> {
    for (bi, bundle) in bundles.iter().enumerate() {
        let total = totals.get(bi).copied().unwrap_or_default();
        let listed: Vec<&String> = bundle.dates.iter().map(|section| &section.date_line).collect();
        let day_sum = listed.iter().fold(Delta::default(), |sum, date| sum.plus(&days[bi].get(*date).copied().unwrap_or_default()));
        for (date, delta) in &days[bi] {
            if !listed.contains(&date) && delta.total() != 0 {
                return Err(refuse("missing", "attribution.has-changes-on-but-that", &[("label", bundle.label.clone()), ("dateLine", date.clone()), ("delta", format_git_delta_sum_brief(delta))]));
            }
        }
        if additive && !delta_sums_equal(&day_sum, &total) {
            return Err(refuse("failed", "attribution.per-day-metric-for-does", &[("kindToken", kind.token().to_owned()), ("label", bundle.label.clone()), ("daySum", format_git_delta_sum_brief(&day_sum)), ("total", format_git_delta_sum_brief(&total))]));
        }
    }
    Ok(())
}

fn assert_equal(a: &Delta, b: &Delta, message: &str) -> Outcome<()> {
    if delta_sums_equal(a, b) { Ok(()) } else { Err(plain(format!("{message} — {} vs {}", format_git_delta_sum_brief(a), format_git_delta_sum_brief(b)))) }
}

/// 🚫️ All bundle-commit metric constraints: days to bundle, bundles to range, languages to range.
pub fn validate_bundle_commit_attribution(git: &Git, base: &str, head: &str, bundles: &[Bundle], derived: &Attribution, runner: &dyn MetricsRunner) -> Outcome<CommitMetrics> {
    validate_bundle_day_deltas_attribution(bundles, &derived.uloc_days, &derived.uloc.bundle_totals, Kind::Uloc, true)?;
    validate_bundle_day_deltas_attribution(bundles, &derived.size_days, &derived.size.bundle_totals, Kind::Size, false)?;
    for (bi, bundle) in bundles.iter().enumerate() {
        let all_days = derived.uloc_days[bi].values().fold(Delta::default(), |sum, d| sum.plus(d));
        assert_equal(&all_days, &derived.uloc.bundle_totals[bi], &format!("commit: all micro-commit days for {} do not add up to the bundle uloc total", bundle.label))?;
    }
    let bundle_sum = derived.uloc.bundle_totals.iter().fold(Delta::default(), |sum, d| sum.plus(d));
    assert_equal(&bundle_sum, &derived.uloc.range_total, "commit: all bundle header uloc totals do not add up to the WIP range — fix bundle attribution")?;
    let size_sum = derived.size.bundle_totals.iter().fold(Delta::default(), |sum, d| sum.plus(d));
    assert_equal(&size_sum, &derived.size.range_total, "commit: all bundle header size totals do not add up to the WIP range — fix bundle attribution")?;
    let metrics = build_commit_metrics_for_range(git, base, head, None, runner)?;
    validate_commit_metrics_delta_sum(&metrics)?;
    assert_equal(&sum_lang_metrics(&metrics.uloc).as_delta(), &derived.uloc.range_total, "commit: footer per-language 📃uloc does not add up to the WIP range total")?;
    assert_equal(&sum_lang_metrics(&metrics.size).as_delta(), &derived.size.range_total, "commit: footer per-language 💾size does not add up to the WIP range total")?;
    Ok(metrics)
}
