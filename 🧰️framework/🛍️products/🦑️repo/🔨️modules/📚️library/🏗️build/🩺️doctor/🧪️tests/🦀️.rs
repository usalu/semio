//! 🧪️ Language-agnostic oracle test of the doctor core: the TypeScript implementation produced `📄️oracle.json` from the shared fixture facts; the Rust core must reproduce every report, rendering, label, redaction and argument decision byte for byte.

use semio_framework_repo_doctor::{analysis, arguments, check_catalogue, clip, command_relevant, label, protocol, redact_command, report, Json, Q, POLICY, RULES};

fn read(source: &str) -> Json { Json::parse(source).expect("authored fixture") }

#[test]
fn the_authored_catalogue_is_consistent() { check_catalogue().unwrap(); }

#[test]
fn reports_and_renderings_match_the_typescript_oracle() {
    let fixture = read(include_str!("🧫️fixtures/🔣️.json"));
    let oracle = read(include_str!("🧫️fixtures/📄️oracle.json"));
    let cases = fixture.g("cases").as_array();
    assert_eq!(cases.len(), oracle.g("cases").as_array().len());
    for (case, expected) in cases.iter().zip(oracle.g("cases").as_array()) {
        let name = case.g("name").s();
        let facts = case.g("facts");
        let analysed = analysis::analyze(facts);
        let built = analysis::build_report(facts, &analysed, case.g("repairs").as_array());
        assert_eq!(built.pretty(), expected.g("report").s(), "report of {name}");
        let en: Vec<String> = expected.g("en").as_array().iter().map(|row| row.s().to_owned()).collect();
        assert_eq!(report::format_in("en", &built), en, "english rendering of {name}");
        let both: Vec<String> = expected.g("both").as_array().iter().map(|row| row.s().to_owned()).collect();
        assert_eq!(report::format(&built, &["en", "de"]), both, "bilingual rendering of {name}");
    }
}

#[test]
fn command_text_helpers_match_the_oracle() {
    let oracle = read(include_str!("🧫️fixtures/📄️oracle.json"));
    for row in oracle.g("strings").as_array() {
        let command = row.g("command").s();
        assert_eq!(label(command), row.g("label").s(), "label of {command}");
        assert_eq!(redact_command(command), row.g("redacted").s(), "redaction of {command}");
        assert_eq!(command_relevant(command), row.g("relevant").as_bool().unwrap(), "relevance of {command}");
    }
    for row in oracle.g("clips").as_array() { assert_eq!(clip(row.g("text").s()), row.g("clip").s()); }
}

#[test]
fn arguments_are_decided_like_the_oracle() {
    let oracle = read(include_str!("🧫️fixtures/📄️oracle.json"));
    for row in oracle.g("argv").as_array() {
        let args: Vec<String> = row.g("args").as_array().iter().map(|word| word.s().to_owned()).collect();
        match (arguments::parse(&args), row.get("ok")) {
            (Ok(parsed), Some(ok)) => {
                assert_eq!((parsed.json, parsed.fix, parsed.dry_run, parsed.strict, parsed.facts, parsed.build_routes), (ok.g("json").as_bool().unwrap(), ok.g("fix").as_bool().unwrap(), ok.g("dryRun").as_bool().unwrap(), ok.g("strict").as_bool().unwrap(), ok.g("facts").as_bool().unwrap(), ok.g("buildRoutes").as_bool().unwrap()), "{args:?}");
                assert_eq!(parsed.only.map(|rows| rows.join(",")), ok.g("only").as_array().first().map(|_| ok.g("only").as_array().iter().map(|word| word.s()).collect::<Vec<_>>().join(",")), "{args:?}");
                assert_eq!(parsed.language.as_deref(), ok.get("language").and_then(Json::as_str), "{args:?}");
            }
            (Err(error), None) => assert_eq!(error, row.g("error").s(), "{args:?}"),
            (outcome, _) => panic!("{args:?}: {outcome:?} differs from the oracle"),
        }
    }
}

#[test]
fn registry_probe_patterns_extract_the_version() {
    use semio_framework_repo_doctor::capture::capture;
    assert_eq!(capture("^v([0-9]+\\.[0-9]+\\.[0-9]+)", "v24.3.1\n").as_deref(), Some("24.3.1"));
    assert_eq!(capture("go version go([0-9]+\\.[0-9]+\\.[0-9]+)", "go version go1.25.2 darwin/arm64").as_deref(), Some("1.25.2"));
    assert_eq!(capture("^ffmpeg version n?([0-9]+\\.[0-9]+(?:\\.[0-9]+)?)", "ffmpeg version 7.1 x").as_deref(), Some("7.1"));
    assert_eq!(capture("version_?([0-9]+)", "wasm-opt version_123").as_deref(), Some("123"));
    assert_eq!(capture("\"protocol\":(1)", "{\"protocol\":1}").as_deref(), Some("1"));
    assert_eq!(capture("^bun ([0-9]+)", "x"), None);
}

fn ids(facts: &Json) -> Vec<String> { analysis::analyze(facts).findings.iter().map(|row| format!("{}:{}", row.id, row.severity)).collect() }

fn patched(facts: &Json, key: &str, patch: &[(&str, Json)]) -> Json {
    let mut copy = facts.clone();
    let mut section = copy.g(key).clone();
    for (name, value) in patch { section.set(name, value.clone()); }
    copy.set(key, section);
    copy
}

#[test]
fn every_catalogued_rule_is_exercised_by_a_fixture_case_and_automatic_fixes_name_their_repair() {
    let fixture = read(include_str!("🧫️fixtures/🔣️.json"));
    let mut used: Vec<String> = fixture.g("cases").as_array().iter().flat_map(|case| case.g("expect").g("findings").as_array().iter().map(|row| row.as_array()[0].s().to_owned())).collect();
    used.sort();
    used.dedup();
    let mut known: Vec<String> = RULES.entries().iter().map(|(id, _)| id.clone()).collect();
    known.sort();
    assert_eq!(used, known);
    let declared: Vec<&str> = POLICY.g("repairs").as_array().iter().map(|row| row.g("id").s()).collect();
    for (id, rule) in RULES.entries() {
        if rule.g("fix").g("kind").s() == "automatic" {
            assert!(declared.contains(&rule.g("fix").g("repair").s()), "{id}");
            assert_eq!(rule.g("fix").g("command").s(), format!("repo doctor --fix --only={}", rule.g("area").s()), "{id}");
        }
    }
}

#[test]
fn findings_are_ordered_by_severity_then_area_and_capped() {
    let fixture = read(include_str!("🧫️fixtures/🔣️.json"));
    let rank = |severity: &str| ["error", "warn", "info"].iter().position(|row| *row == severity).unwrap();
    let areas = semio_framework_repo_doctor::areas();
    for case in fixture.g("cases").as_array() {
        let list = analysis::analyze(case.g("facts")).findings;
        for pair in list.windows(2) {
            assert!(rank(pair[0].severity) <= rank(pair[1].severity), "{}", case.g("name").s());
            if pair[0].severity == pair[1].severity { assert!(areas.iter().position(|row| *row == pair[0].area) <= areas.iter().position(|row| *row == pair[1].area), "{}", case.g("name").s()); }
        }
    }
    let cycles: Vec<Json> = (0..600).map(|index| Json::obj().with("members", Json::arr([Json::str(format!("{index}/0")), Json::str(format!("{}/0", index + 1))])).with("victim", Json::str("x"))).collect();
    let leases = Json::obj().with("holders", Json::arr([])).with("waiters", Json::arr([])).with("cycles", Json::Arr(cycles)).with("violations", Json::arr([])).with("registry", Json::obj().with("folders", Json::Int(0)).with("orphanFolders", Json::Int(0)).with("deadEntries", Json::Int(0)).with("liveEntries", Json::Int(0))).with("deadTickets", Json::Int(0)).with("deadHolders", Json::arr([]));
    let mut many = fixture.g("cases").as_array()[0].g("facts").clone();
    many.set("leases", leases);
    assert_eq!(analysis::analyze(&many).findings.len() as f64, protocol().g("maximumFindings").n());
}

#[test]
fn the_boundaries_of_every_numeric_threshold_in_the_policy_are_exact() {
    let fixture = read(include_str!("🧫️fixtures/🔣️.json"));
    let base = fixture.g("cases").as_array()[0].g("facts").clone();
    let (host, leases) = (POLICY.g("host"), POLICY.g("leases"));
    let with_host = |name: &str, value: f64| patched(&base, "host", &[(name, Json::Float(value))]);
    assert_eq!(ids(&with_host("load", host.g("loadPerCoreWarn").n() * 10.0 - 0.01)), Vec::<String>::new());
    assert_eq!(ids(&with_host("load", host.g("loadPerCoreWarn").n() * 10.0)), ["host.load-high:warn"]);
    assert_eq!(ids(&with_host("load", host.g("loadPerCoreError").n() * 10.0)), ["host.load-high:error"]);
    let lease = |waited: f64| {
        let waiter = Json::obj().with("resource", Json::str("r")).with("hash", Json::str("a".repeat(64))).with("mode", Json::str("exclusive")).with("pid", Json::Int(5)).with("waitedSeconds", Json::Float(waited)).with("class", Json::str("c")).with("owner", Json::str("o")).with("position", Json::Null).with("queued", Json::Null).with("blockers", Json::arr([])).with("command", Json::str(""));
        patched(&base, "leases", &[("holders", Json::arr([])), ("waiters", Json::arr([waiter]))])
    };
    assert_eq!(ids(&lease(leases.g("waitWarnSeconds").n() - 1.0)), Vec::<String>::new());
    assert_eq!(ids(&lease(leases.g("waitWarnSeconds").n())), ["leases.wait-long:warn"]);
    assert_eq!(ids(&lease(leases.g("waitErrorSeconds").n())), ["leases.wait-long:error"]);
}

#[test]
fn zz_temporary_print_oracle_rows() {
    let fixture = read(include_str!("🧫️fixtures/🔣️.json"));
    for case in fixture.g("cases").as_array().iter().filter(|case| case.g("name").s().starts_with("graph image missing")) {
        let analysed = analysis::analyze(case.g("facts"));
        let built = analysis::build_report(case.g("facts"), &analysed, case.g("repairs").as_array());
        let row = Json::obj().with("name", case.g("name").clone()).with("report", Json::Str(built.pretty())).with("en", Json::Arr(report::format_in("en", &built).into_iter().map(Json::Str).collect())).with("both", Json::Arr(report::format(&built, &["en", "de"]).into_iter().map(Json::Str).collect()));
        let found: Vec<String> = analysed.findings.iter().map(|row| format!("{}:{}", row.id, row.severity)).collect();
        println!("ORACLEROW {}", row.compact());
        println!("FOUND {:?} VERDICT {}", found, built.g("verdict").s());
    }
}

#[test]
fn published_backing_loss_blocks_doctor_without_a_pending_publication() {
    let finding = |state, publication| {
        let partition = Json::obj().with("id", Json::str("leases"))
            .with("state", Json::str(state)).with("publication", Json::str(publication));
        let facts = Json::obj().with("storage", Json::obj().with("partitions", Json::Arr(vec![partition])));
        analysis::analyze(&facts).findings.into_iter()
            .find(|row| row.id.starts_with("storage.published-backing-"))
    };
    for state in ["published-backing-missing", "published-backing-unverified"] {
        let blocked = finding(state, "none").expect("published backing finding");
        assert_eq!(blocked.id, format!("storage.{state}"));
        assert_eq!(blocked.severity, "error");
        assert!(finding(state, "intent").is_none());
    }
    assert!(finding("image-backed", "none").is_none());
}
