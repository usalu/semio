//! 🔎️ The shared cases of the holder census, the same file the TypeScript test and its Python oracle read.
//! @see ./🔣️.json

use semio_framework_holder_census::{ask, asked, judge, judge_listing, listed_name, Listing, Answer, Holder, Of, Question, Reason, Run};
use semio_framework_io_ordered_json::Json;

fn vectors() -> Json { Json::parse(include_str!("🔣️.json")).expect("vectors") }

fn word(row: &Json, key: &str) -> String { row.get(key).and_then(Json::as_str).unwrap_or_default().to_owned() }

fn words(row: Option<&Json>) -> Vec<String> { row.map(|row| row.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect()).unwrap_or_default() }

fn question(row: &Json) -> Question {
    let of = match word(row, "of").as_str() { "paths" => Of::Paths, "mount" => Of::Mount, _ => Of::Tree };
    Question { of, paths: words(row.get("paths")) }
}

fn expected(row: &Json) -> Answer {
    match word(row, "kind").as_str() {
        "free" => Answer::Free,
        "held" => Answer::Held(row.get("holders").map_or(&[][..], Json::as_array).iter().map(|holder| Holder { pid: holder.get("pid").and_then(Json::as_f64).unwrap_or_default() as u32, command: word(holder, "command") }).collect()),
        _ => {
            let reason = [Reason::NoCensus, Reason::NoProgram, Reason::Timeout, Reason::Failed, Reason::Unreadable].into_iter().find(|reason| reason.key() == word(row, "reason")).expect("declared reason");
            Answer::Unknown { reason, detail: word(row, "detail") }
        }
    }
}

#[test]
fn every_case_has_the_declared_answer() {
    let vectors = vectors();
    for case in vectors.get("cases").expect("cases").as_array() {
        let run = case.get("run").expect("run");
        let ran = Run { status: run.get("status").and_then(Json::as_f64).map(|status| status as i32), stdout: word(run, "stdout"), stderr: word(run, "stderr"), timed_out: run.get("timedOut").and_then(Json::as_bool) == Some(true), missing: run.get("missing").and_then(Json::as_bool) == Some(true) };
        let ignored = words(case.get("ignore"));
        let unresolved = words(case.get("unresolved"));
        let real = |path: &str| (!unresolved.iter().any(|row| row == path)).then(|| path.to_owned());
        assert_eq!(judge(&ran, &question(case.get("question").expect("question")), &|holder| ignored.contains(&holder.command), &real), expected(case.get("answer").expect("answer")), "{}", word(case, "name"));
    }
}

#[test]
fn absent_paths_are_left_out_of_the_question() {
    for row in vectors().get("asked").expect("asked").as_array() {
        let exists = words(row.get("exists"));
        assert_eq!(asked(&question(row.get("question").expect("question")), &|path| exists.iter().any(|row| row == path)), question(row.get("asked").expect("asked")), "{}", word(row, "name"));
    }
}

#[test]
fn a_listing_is_unknown_unless_it_ran_and_covers_only_what_it_read() {
    for row in vectors().get("listings").expect("listings").as_array() {
        let run = row.get("run").expect("run");
        let listing = judge_listing(&word(row, "listing"), Run { status: run.get("status").and_then(Json::as_f64).map(|status| status as i32), stdout: word(run, "stdout"), stderr: word(run, "stderr"), ..Run::default() });
        let covers = listing.covers(&words(row.get("paths")), &|path| Some(path.to_owned()));
        assert_eq!((matches!(listing, Listing::Listed { .. }), covers), (row.get("listed").and_then(Json::as_bool) == Some(true), row.get("covers").and_then(Json::as_bool) == Some(true)), "{}", word(row, "name"));
    }
}

#[cfg(unix)]
#[test]
fn the_real_census_finds_an_open_file_and_calls_a_closed_one_free() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join(format!("holder-census-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let held = root.join("held").to_string_lossy().into_owned();
    let closed = root.join("closed").to_string_lossy().into_owned();
    std::fs::write(&closed, "").unwrap();
    let open = std::fs::File::create(&held).unwrap();
    let answer = ask(&Question::paths([held]), &|_| false, &|| false);
    assert!(matches!(&answer, Answer::Held(rows) if rows.iter().any(|row| row.pid == std::process::id())), "{answer:?}");
    drop(open);
    assert_eq!(ask(&Question::paths([closed]), &|_| false, &|| false), Answer::Free);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn listed_names_are_the_names_the_file_system_holds() {
    for row in vectors().get("names").expect("names").as_array() { assert_eq!(listed_name(&word(row, "escaped")), word(row, "name")); }
}
