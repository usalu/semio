//! 🧱️ Language-agnostic corpus rows of the pure commit modules, produced by the TypeScript oracle and replayed here; rows of a `*Defects` list record known TypeScript defects and are not replayed.

use semio_framework_repo_commit::body::{commit_bundle_body_error, parse_commit_bundle_body};
use semio_framework_repo_commit::bullets::{bullet_lead_emoji, format_bullet_line, normalize_bullet_lines, path_tokens_for_bullet_coverage, staged_area_counts, uncovered_staged_areas};
use semio_framework_repo_commit::digest::{clip, excerpt_picks, parse_raw_numstat, render_row, render_tally, tally, tree_rows, Change, Tally, EXCERPT_CHURN_LIMIT};
use semio_framework_repo_commit::bundle_model::{is_date_section, wip_subject_epoch, Delta};
use semio_framework_repo_commit::clock::Moment;
use semio_framework_repo_commit::contributor::Contributor;
use semio_framework_repo_commit::counter::{bump_counter_from_history, extract_counter, extract_numeric_counter, format_second, line1_base_from_bundle_tag};
use semio_framework_repo_commit::dates::{extract_from_body, extract_from_commit, extract_from_subject, format_bundle_date_line, normalize_date_line};
use semio_framework_repo_commit::labels::{bundle_scope_label_error, emoji_cluster_count_in_line, is_bundle_scope_line, label_path_tokens, leading_emoji_cluster_count, normalize_bundle_scope_label};
use semio_framework_repo_commit::metrics::deltas::{path_under_prefixes, paths_from_numstat_row, split_numstat_delta};
use semio_framework_repo_commit::metrics::format::{append_git_delta_suffix, format_metric_body, format_metric_loc_count, format_metric_ratio, format_metric_size_count, language_slug, round_significant, Body, Kind};
use semio_framework_repo_commit::metrics::path_rules::{classify_path, language_emoji, normalize_repo_path, should_skip_path};
use semio_framework_repo_commit::metrics::uloc::{count_json_keys, count_unified_loc_for_file, diff_json_uloc};
use semio_framework_repo_commit::prepare_commands::{format_commit_prepare_agent_reply, format_commit_prepare_commands};
use semio_framework_repo_commit::steps::{is_commit_prepare_only, parse_commit_steps};
use serde_json::Value;

fn corpus(folder: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(folder).join("\u{1F9EA}\u{FE0F}tests").join("\u{1F523}\u{FE0F}.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("corpus json")
}

fn rows<'a>(corpus: &'a Value, key: &str) -> &'a Vec<Value> {
    corpus[key].as_array().unwrap_or_else(|| panic!("rows {key}"))
}

fn s(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().map(|list| list.iter().map(|item| s(item).to_owned()).collect()).unwrap_or_default()
}

fn delta(value: &Value) -> Delta {
    Delta { added: value["added"].as_i64().unwrap_or(0), removed: value["removed"].as_i64().unwrap_or(0), edited: value["edited"].as_i64().unwrap_or(0) }
}

fn moment(value: &Value) -> Moment {
    Moment::of(&value.as_array().unwrap().iter().map(|part| part.as_i64().unwrap()).collect::<Vec<_>>())
}

fn option(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

#[test]
fn labels() {
    let c = corpus("\u{1F3F7}\u{FE0F}labels");
    for row in rows(&c, "lead") { assert_eq!(leading_emoji_cluster_count(s(&row["line"])) as i64, row["expected"].as_i64().unwrap(), "{row}"); }
    for row in rows(&c, "anywhere") { assert_eq!(emoji_cluster_count_in_line(s(&row["line"])) as i64, row["expected"].as_i64().unwrap(), "{row}"); }
    for row in rows(&c, "normalize") { assert_eq!(normalize_bundle_scope_label(s(&row["line"])), s(&row["expected"]), "{row}"); }
    for row in rows(&c, "tokens") { assert_eq!(label_path_tokens(s(&row["label"])), strings(&row["expected"]), "{row}"); }
    for row in rows(&c, "scopeErrors") { assert!(match row["message"].as_str() { None => bundle_scope_label_error(s(&row["line"])).is_none(), Some(message) => bundle_scope_label_error(s(&row["line"])).is_some_and(|error| error.contains(message)) }, "{row}"); }
    for row in rows(&c, "scopeLine") { assert_eq!(is_bundle_scope_line(s(&row["line"])), row["expected"].as_bool().unwrap(), "{row}"); }
}

#[test]
fn dates() {
    let c = corpus("\u{1F4C5}\u{FE0F}dates");
    for row in rows(&c, "subject") { assert_eq!(extract_from_subject(s(&row["subject"])), option(&row["expected"]), "{row}"); }
    for row in rows(&c, "body") { assert_eq!(extract_from_body(s(&row["body"])), option(&row["expected"]), "{row}"); }
    for row in rows(&c, "commit") { assert_eq!(extract_from_commit(s(&row["subject"]), s(&row["body"])), option(&row["expected"]), "{row}"); }
    for row in rows(&c, "normalize") { assert_eq!(normalize_date_line(s(&row["line"])), s(&row["expected"]), "{row}"); }
    for row in rows(&c, "format") {
        assert_eq!(format_bundle_date_line(s(&row["line"]), &delta(&row["ulocDelta"]), &delta(&row["sizeDelta"]), row["ulocBloc"].as_i64().unwrap(), row["sizeBloc"].as_i64().unwrap()), s(&row["expected"]), "{row}");
    }
    for row in rows(&c["bundleModel"], "wip") { assert_eq!(wip_subject_epoch(s(&row["subject"])).map(str::to_owned), option(&row["expected"]), "{row}"); }
    for row in rows(&c["bundleModel"], "date") { assert_eq!(is_date_section(s(&row["line"])), row["expected"].as_bool().unwrap(), "{row}"); }
}

fn contributor(value: &Value) -> Contributor {
    Contributor::from_json(value)
}

#[test]
fn counter() {
    let c = corpus("\u{1F522}\u{FE0F}counter");
    for row in rows(&c, "extract") {
        let found = extract_counter(s(&row["subject"]));
        match row["expected"].as_object() {
            Some(expected) => assert_eq!(found, Some((expected["nnn"].as_u64().unwrap(), s(&expected["line1Base"]).to_owned())), "{row}"),
            None => assert_eq!(found, None, "{row}"),
        }
    }
    for row in rows(&c, "numeric") { assert_eq!(extract_numeric_counter(s(&row["subject"])), row["expected"].as_u64(), "{row}"); }
    for row in rows(&c, "tag") { assert_eq!(line1_base_from_bundle_tag(s(&row["tag"])), option(&row["expected"]), "{row}"); }
    for row in rows(&c, "bump") {
        let subjects = strings(&row["subjects"]);
        let got = bump_counter_from_history(&subjects, &contributor(&row["contributor"]), &moment(&row["now"]), row["wip"].as_str()).expect("bump");
        assert_eq!(got, (s(&row["expected"]["line1Base"]).to_owned(), s(&row["expected"]["nnn"]).to_owned()), "{row}");
    }
    for row in rows(&c, "bumpErrors") {
        let failure = bump_counter_from_history(&strings(&row["subjects"]), &contributor(&row["contributor"]), &Moment::of(&[2026, 10, 21]), None).expect_err("refused");
        assert!(failure.to_string().contains(s(&row["message"])), "{row}: {failure}");
    }
    for row in rows(&c, "second") { assert_eq!(format_second(&moment(&row["now"])), s(&row["expected"]), "{row}"); }
}

#[test]
fn steps() {
    let c = corpus("\u{1FA9C}\u{FE0F}steps");
    for row in rows(&c, "parse") {
        let got = parse_commit_steps(&strings(&row["segments"]));
        assert_eq!((got.tag, got.squash, got.push), (row["expected"]["tag"].as_bool().unwrap(), row["expected"]["squash"].as_bool().unwrap(), row["expected"]["push"].as_bool().unwrap()), "{row}");
    }
    for row in rows(&c, "prepareOnly") { assert_eq!(is_commit_prepare_only(&strings(&row["segments"])), row["expected"].as_bool().unwrap(), "{row}"); }
}

#[test]
fn bullets() {
    let c = corpus("\u{1F538}\u{FE0F}bullets");
    for row in rows(&c, "lead") { assert_eq!(bullet_lead_emoji(s(&row["line"])), s(&row["expected"]), "{row}"); }
    for row in rows(&c, "format") { assert_eq!(format_bullet_line(s(&row["line"])), s(&row["expected"]), "{row}"); }
    assert_eq!(normalize_bullet_lines(s(&c["normalize"]["text"])), strings(&c["normalize"]["expected"]));
    assert_eq!(normalize_bullet_lines(s(&c["normalize"]["capText"])), strings(&c["normalize"]["capExpected"]));
    for row in rows(&c, "tokens") { assert_eq!(path_tokens_for_bullet_coverage(s(&row["path"])), strings(&row["expected"]), "{row}"); }
    for row in rows(&c, "staged") { assert_eq!(uncovered_staged_areas(&strings(&row["bullets"]), &strings(&row["staged"])), strings(&row["expected"]), "{row}"); }
}

#[test]
fn body() {
    let c = corpus("\u{1F4DC}\u{FE0F}body");
    let valid = parse_commit_bundle_body(s(&c["valid"]["text"])).expect("valid body");
    let expected = c["valid"]["expected"].as_array().unwrap();
    assert_eq!(valid.len(), expected.len());
    for (bundle, want) in valid.iter().zip(expected) {
        assert_eq!(bundle.label, s(&want["label"]));
        assert_eq!(bundle.dates.len(), want["dates"].as_array().unwrap().len());
        for (day, wanted) in bundle.dates.iter().zip(want["dates"].as_array().unwrap()) {
            assert_eq!((day.date_line.as_str(), &day.bullets), (s(&wanted["dateLine"]), &strings(&wanted["bullets"])));
        }
    }
    for row in rows(&c, "errors") {
        let failure = parse_commit_bundle_body(s(&row["text"])).expect_err("refused");
        assert!(failure.to_string().contains(s(&row["message"])), "{row}: {failure}");
    }
    for row in rows(&c, "bodyErrors") { assert!(match row["message"].as_str() { None => commit_bundle_body_error(s(&row["text"])).is_none(), Some(message) => commit_bundle_body_error(s(&row["text"])).is_some_and(|error| error.contains(message)) }, "{row}"); }
}

#[test]
fn prepare_commands() {
    let c = corpus("\u{1F4CB}\u{FE0F}prepare-commands");
    for row in rows(&c, "cases") { assert_eq!(format_commit_prepare_commands(s(&row["tagName"]), s(&row["wipSha"]), row["messageFile"].as_str()), s(&row["expected"]), "{row}"); }
    let reply = &c["reply"];
    let text = format_commit_prepare_agent_reply(s(&reply["tagName"]), s(&reply["wipSha"]), reply["messageFile"].as_str(), s(&reply["commitMessage"]));
    assert!(text.contains(s(&reply["tagName"]).trim()) && text.ends_with("```\n"));
}

#[test]
fn metric_format() {
    let c = corpus("\u{1F4CA}\u{FE0F}metrics/\u{1F3A8}\u{FE0F}format");
    for row in rows(&c, "count") {
        let n = row["n"].as_f64().unwrap();
        assert_eq!((format_metric_loc_count(n), format_metric_size_count(n)), (s(&row["loc"]).to_owned(), s(&row["size"]).to_owned()), "{row}");
    }
    for row in rows(&c, "ratio") { assert_eq!(format_metric_ratio(row["n"].as_f64().unwrap()), s(&row["expected"]), "{row}"); }
    for row in rows(&c, "slug") { assert_eq!(language_slug(s(&row["lang"])), s(&row["expected"]), "{row}"); }
    for row in rows(&c, "round") { assert_eq!(round_significant(row["n"].as_f64().unwrap(), row["digits"].as_i64().unwrap() as i32), row["expected"].as_f64().unwrap(), "{row}"); }
    for row in rows(&c, "body") {
        let kind = if s(&row["kind"]) == "uloc" { Kind::Uloc } else { Kind::Size };
        assert_eq!(format_metric_body(&Body { kind, code: row["code"].as_f64().unwrap(), delta: delta(row), lang: row["langEmoji"].as_str().zip(row["langSlug"].as_str()) }), s(&row["expected"]), "{row}");
    }
    for row in rows(&c, "suffix") { assert_eq!(append_git_delta_suffix(s(&row["line"]), &delta(&row["delta"])), s(&row["expected"]), "{row}"); }
}

#[test]
fn metric_deltas_uloc_and_paths() {
    let c = corpus("\u{1F4CA}\u{FE0F}metrics/\u{1F500}\u{FE0F}deltas");
    for row in rows(&c, "split") {
        let got = split_numstat_delta(row["added"].as_i64().unwrap(), row["removed"].as_i64().unwrap());
        assert_eq!((got.edited, got.added, got.removed), (row["edited"].as_i64().unwrap(), row["netAdded"].as_i64().unwrap(), row["netRemoved"].as_i64().unwrap()), "{row}");
    }
    for row in rows(&c, "prefix") { assert_eq!(path_under_prefixes(s(&row["path"]), &strings(&row["prefixes"])), row["expected"].as_bool().unwrap(), "{row}"); }
    for row in rows(&c, "paths") { assert_eq!(paths_from_numstat_row(s(&row["field"])), strings(&row["expected"]), "{row}"); }
    let u = corpus("\u{1F4CA}\u{FE0F}metrics/\u{1F522}\u{FE0F}uloc");
    for row in rows(&u, "keys") { assert_eq!(count_json_keys(s(&row["text"])) as i64, row["expected"].as_i64().unwrap(), "{row}"); }
    for row in rows(&u, "diff") { assert_eq!(diff_json_uloc(row["before"].as_str(), row["after"].as_str()), row["expected"].as_object().map(|_| delta(&row["expected"])), "{row}"); }
    for row in rows(&u, "loc") { assert_eq!(count_unified_loc_for_file(s(&row["path"]), s(&row["data"])) as i64, row["expected"].as_i64().unwrap(), "{row}"); }
}

#[test]
fn metric_path_rules() {
    let c = corpus("\u{1F4CA}\u{FE0F}metrics/\u{1F6E4}\u{FE0F}path-rules");
    for row in rows(&c, "normalize") { assert_eq!(normalize_repo_path(s(&row["path"])), s(&row["expected"]), "{row}"); }
    for row in rows(&c, "skip") { assert_eq!(should_skip_path(s(&row["path"])), row["expected"].as_bool().unwrap(), "{row}"); }
    for row in rows(&c, "classify") { assert_eq!(classify_path(s(&row["path"])), s(&row["expected"]), "{row}"); }
    for row in rows(&c, "emoji") { assert_eq!(language_emoji(s(&row["lang"])), s(&row["expected"]), "{row}"); }
}

fn changes(value: &Value) -> Vec<Change> {
    value.as_array().unwrap().iter().map(|change| Change { status: s(&change["status"]).chars().next().unwrap(), path: s(&change["path"]).to_owned(), added: change["added"].as_i64().unwrap(), removed: change["removed"].as_i64().unwrap(), binary: change["binary"].as_bool().unwrap() }).collect()
}

#[test]
fn digest() {
    let c = corpus("\u{1F5DC}\u{FE0F}digest");
    assert_eq!(EXCERPT_CHURN_LIMIT, c["constants"]["excerptChurnLimit"].as_i64().unwrap());
    for row in rows(&c, "tally") {
        let t = tally(&changes(&row["changes"]));
        let e = &row["expected"];
        assert_eq!(t, Tally { files: e["files"].as_i64().unwrap(), added: e["added"].as_i64().unwrap(), removed: e["removed"].as_i64().unwrap(), created: e["created"].as_i64().unwrap(), modified: e["modified"].as_i64().unwrap(), deleted: e["deleted"].as_i64().unwrap() }, "{row}");
        assert_eq!(render_tally(&t), s(&row["rendered"]), "{row}");
    }
    for row in rows(&c, "tree") { assert_eq!(tree_rows(&changes(&row["changes"]), row["limit"].as_u64().unwrap() as usize).iter().map(render_row).collect::<Vec<_>>(), strings(&row["expected"]), "{row}"); }
    for row in rows(&c, "excerpts") { assert_eq!(excerpt_picks(&changes(&row["changes"]), row["max"].as_u64().unwrap() as usize), strings(&row["expected"]), "{row}"); }
    for row in rows(&c, "clip") { assert_eq!(clip(s(&row["patch"]), row["bytes"].as_u64().unwrap() as usize), (s(&row["kept"]), row["dropped"].as_u64().unwrap() as usize), "{row}"); }
    for row in rows(&c, "parse") { assert_eq!(parse_raw_numstat(s(&row["raw"]).as_bytes()), changes(&row["expected"]), "{row}"); }
    for row in rows(&c, "areas") {
        let expected: Vec<(String, usize)> = row["expected"].as_array().unwrap().iter().map(|pair| (s(&pair[0]).to_owned(), pair[1].as_u64().unwrap() as usize)).collect();
        assert_eq!(staged_area_counts(&strings(&row["staged"])), expected, "{row}");
    }
}
