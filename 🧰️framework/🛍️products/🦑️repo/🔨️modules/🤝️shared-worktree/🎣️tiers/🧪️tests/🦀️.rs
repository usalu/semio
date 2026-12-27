//! 🧪️ Plays the language-agnostic vectors of the tiers (delays, percentiles, latency, hot sets, tier clocks) that the TypeScript module and the Python oracle play too.
//! @see ./🧫️fixtures/🔣️.json

use super::*;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn same(got: &Value, want: &Value, label: &str) {
    match want {
        Value::Object(rows) => for (key, value) in rows { same(&got[key], value, &format!("{label}.{key}")); },
        Value::Number(number) => assert_eq!(got.as_f64(), number.as_f64(), "{label}"),
        other => assert_eq!(got, other, "{label}"),
    }
}

#[test]
fn delays_follow_the_duty_cycle() {
    for row in fixture()["delays"].as_array().unwrap() {
        assert_eq!(next_delay(row["floor"].as_f64().unwrap(), row["cost"].as_f64().unwrap(), row["duty"].as_f64().unwrap()), row["expect"].as_u64().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn percentiles_are_nearest_rank() {
    for row in fixture()["percentiles"].as_array().unwrap() {
        let values: Vec<f64> = row["values"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        assert_eq!(percentile(&values, 50.0), row["p50"].as_f64(), "{}", row["name"]);
        assert_eq!(percentile(&values, 95.0), row["p95"].as_f64(), "{}", row["name"]);
    }
}

#[test]
fn latency_keeps_the_newest_samples_and_forgets_old_ones() {
    for row in fixture()["latencies"].as_array().unwrap() {
        let clock = std::rc::Rc::new(std::cell::Cell::new(1_000_000.0));
        let seen = clock.clone();
        let mut latency = Latency::with(100, 600_000.0, 3_600_000.0, Box::new(move || seen.get()));
        for step in row["steps"].as_array().unwrap() {
            match step["do"].as_str().unwrap() {
                "advance" => clock.set(clock.get() + step["ms"].as_f64().unwrap()),
                "expect" => same(&latency.report(), &step["report"], row["name"].as_str().unwrap()),
                kind => for index in 0..step["count"].as_u64().unwrap_or(1) {
                    let ms = step["ms"].as_f64().unwrap() + index as f64;
                    if kind == "publish" { latency.publish(ms) } else { latency.apply(ms) }
                },
            }
        }
    }
    let silent = Latency::new();
    assert_eq!(silent.report()["samples"], json!({"publish": 0, "apply": 0}));
    latency_ignores_non_finite();
}

fn latency_ignores_non_finite() {
    let mut latency = Latency::new();
    latency.apply(f64::NAN);
    latency.apply(f64::INFINITY);
    assert_eq!(latency.report()["samples"]["apply"], 0);
}

#[test]
fn the_hot_set_renews_expires_and_ignores_bulk_notes() {
    for row in fixture()["hotSets"].as_array().unwrap() {
        let mut hot = HotSet::new(row["limit"].as_u64().unwrap() as usize, row["ttl"].as_u64().unwrap());
        for step in row["steps"].as_array().unwrap() {
            let at = step["at"].as_u64().unwrap();
            match step["do"].as_str().unwrap() {
                "note" => hot.note(step["path"].as_str().unwrap(), at),
                "noteMany" => { let paths: Vec<&str> = step["paths"].as_array().unwrap().iter().map(|path| path.as_str().unwrap()).collect(); hot.note_many(paths, step["count"].as_u64().unwrap() as usize, at, 500); }
                _ => {
                    if let Some(want) = step["snapshot"].as_array() { assert_eq!(hot.snapshot(at), want.iter().map(|path| path.as_str().unwrap().to_owned()).collect::<Vec<_>>(), "{}", row["name"]); }
                    if let Some(rows) = step["has"].as_object() { for (path, present) in rows { assert_eq!(hot.has(path), present.as_bool().unwrap(), "{path}"); } }
                }
            }
        }
    }
    assert_eq!((HotSet::standard().limit, HotSet::standard().ttl), (20_000, 600_000));
}

#[test]
fn tier_clocks_report_cost_and_duty() {
    for row in fixture()["tierClocks"].as_array().unwrap() {
        let mut clocks = TierClocks::default();
        for record in row["records"].as_array().unwrap() {
            let tier = Tier::ALL.into_iter().find(|tier| tier.name() == record["tier"]).unwrap();
            let (cost, floor, duty) = (record["cost"].as_f64().unwrap(), record["floor"].as_f64().unwrap(), record["duty"].as_f64().unwrap());
            clocks.record(tier, cost, next_delay(floor, cost, duty) as f64);
        }
        same(&clocks.report(), &row["expect"], row["name"].as_str().unwrap());
    }
}

#[test]
fn the_directory_table_visits_each_present_directory_once_per_pass() {
    let mut table = DirectoryTable::new();
    let names = |table: &mut DirectoryTable| { let mut found = Vec::new(); table.begin(); while let Some(name) = table.next() { found.push(name); } found };
    for index in 0..3000 { table.set(&format!("d{index}"), index as f64); }
    table.set("", 5.0);
    assert_eq!((table.size, table.get("d7"), table.has("nope")), (3001, Some(7.0), false));
    assert_eq!(names(&mut table).len(), 3001);
    for index in (0..3000).step_by(2) { table.delete(&format!("d{index}")); }
    table.delete("never-known");
    assert_eq!((table.size, table.get("d2")), (1501, None));
    let kept = names(&mut table);
    assert!(kept.len() == 1501 && kept.contains(&String::new()) && !kept.contains(&"d4".to_owned()));
    table.set("d4", 99.0);
    let again = names(&mut table);
    assert_eq!((again.len(), again.iter().collect::<std::collections::HashSet<_>>().len()), (1502, 1502));
    table.set("d4", 100.0);
    assert_eq!((table.get("d4"), table.size), (Some(100.0), 1502));
}

#[test]
fn shallow_directories_stop_at_three_levels() {
    let mut table = DirectoryTable::new();
    for path in ["", "a", "a/b", "a/b/c", "a/b/c/d"] { table.set(path, 1.0); }
    assert_eq!(table.shallow(), vec!["", "a", "a/b", "a/b/c"]);
}

fn cursor_of(value: &Value) -> Option<ScanCursor> {
    if value.is_null() { return None; }
    Some(ScanCursor { started_ms: value["startedMs"].as_f64().unwrap(), mtime_ms: value["mtimeMs"].as_f64().unwrap(), id: value["id"].as_u64().unwrap() })
}

#[test]
fn scan_orders_resume_behind_the_last_covered_file() {
    for row in fixture()["scanOrders"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let times: Vec<f64> = row["mtimes"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        let mtime_of = |id: u64| times[id as usize];
        let ids: Vec<u64> = row["ids"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect();
        let order = recency_order(&ids, mtime_of);
        assert_eq!(order, row["order"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect::<Vec<_>>(), "{name}");
        for resume in row["resumes"].as_array().unwrap() {
            let got = scan_resume(&order, mtime_of, cursor_of(&resume["cursor"]).as_ref(), resume["now"].as_f64().unwrap(), resume["maxAgeMs"].as_f64().unwrap());
            assert_eq!(got as u64, resume["expect"].as_u64().unwrap(), "{name}");
        }
        for cut in row["cursorAt"].as_array().unwrap() {
            assert_eq!(scan_cursor_at(&order, mtime_of, cut["done"].as_u64().unwrap() as usize, cut["startedMs"].as_f64().unwrap()), cursor_of(&cut["expect"]), "{name}");
        }
    }
}

#[test]
fn cursor_texts_are_read_only_when_they_are_exactly_a_cursor() {
    for row in fixture()["cursorTexts"].as_array().unwrap() {
        assert_eq!(decode_scan_cursor(row["text"].as_str().unwrap()), cursor_of(&row["expect"]), "{}", row["name"]);
    }
}

#[test]
fn recent_directories_are_the_parents_of_the_newest_files() {
    for row in fixture()["recentDirectories"].as_array().unwrap() {
        let rows: Vec<(String, f64)> = row["rows"].as_array().unwrap().iter().map(|item| (item["path"].as_str().unwrap().to_owned(), item["mtimeMs"].as_f64().unwrap())).collect();
        let got = recent_directories(&rows, row["sinceMs"].as_f64().unwrap(), row["fileLimit"].as_u64().unwrap() as usize, row["dirLimit"].as_u64().unwrap() as usize);
        assert_eq!(json!(got), row["expect"], "{}", row["name"]);
    }
}

#[test]
fn the_event_source_probe_goes_dead_after_two_missed_probes_and_lives_again_on_an_event() {
    for row in fixture()["eventSources"].as_array().unwrap() {
        let steps = row["steps"].as_array().unwrap();
        let mut state = EventSource::start(steps[0]["now"].as_f64().unwrap());
        for step in steps {
            let (next, probe) = state.step(step["now"].as_f64().unwrap(), step["seenMs"].as_f64(), &EVENT_SOURCE_POLICY);
            state = next;
            assert_eq!((state.state.name(), state.misses as u64, probe), (step["state"].as_str().unwrap(), step["misses"].as_u64().unwrap(), step["probe"].as_bool().unwrap()), "{} at {}", row["name"], step["now"]);
        }
    }
}

#[test]
fn a_new_event_daemon_generation_is_a_restart_of_the_shared_vector() {
    let program = event_daemon_policy()["program"].as_str().unwrap().to_owned();
    for row in fixture()["eventDaemons"].as_array().unwrap() {
        let mut known = None;
        for (index, step) in row["steps"].as_array().unwrap().iter().enumerate() {
            let (next, restarted) = event_daemon_step(known, event_daemon_generation(step["listing"].as_str().unwrap(), &program));
            known = next;
            assert_eq!((known.as_ref().map(|generation| generation.pid as u64), restarted), (step["pid"].as_u64(), step["restarted"].as_bool().unwrap()), "{} step {}", row["name"], index);
        }
    }
}

#[test]
fn a_directory_pass_resumes_only_while_the_learnt_order_is_the_same() {
    let mut table = DirectoryTable::new();
    for path in ["", "a", "a/b", "c", "c/d"] { table.set(path, 1.0); }
    table.begin();
    for _ in 0..3 { table.next(); }
    let (position, last) = table.position();
    let last = last.unwrap().to_owned();
    assert_eq!((position, last.as_str()), (3, "a/b"));
    let mut again = DirectoryTable::new();
    for path in ["", "a", "a/b", "c", "c/d", "e"] { again.set(path, 1.0); }
    again.begin();
    assert!(again.resume(position, &last));
    assert_eq!(again.next().as_deref(), Some("c"));
    let mut other = DirectoryTable::new();
    for path in ["", "c", "a", "a/b"] { other.set(path, 1.0); }
    other.begin();
    assert!(!other.resume(position, &last));
    assert_eq!(other.next().as_deref(), Some(""));
    assert!(!again.resume(0, ""));
}

#[test]
fn publish_rounds_take_hot_paths_first_and_cap_the_bulk() {
    for row in fixture()["publishSplits"].as_array().unwrap() {
        let paths: Vec<String> = row["paths"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        let (take, rest) = publish_split(&paths, row["cap"].as_u64().unwrap() as usize);
        assert_eq!(json!(take), row["take"], "{}", row["name"]);
        assert_eq!(json!(rest), row["rest"], "{}", row["name"]);
    }
}

#[test]
fn echo_reverts_follow_the_shared_vectors() {
    assert_eq!(echo_revert_window_seconds(), 120);
    for row in fixture()["echoReverts"].as_array().unwrap() {
        let record = row["record"].as_object().map(|record| EchoRecord { replaced: record["replacedSha256"].as_str().unwrap().to_owned(), applied: record["appliedSha256"].as_str().unwrap().to_owned(), at_ms: record["atMs"].as_u64().unwrap(), stamp_ms: record["stampMs"].as_u64().unwrap() });
        let verdict = echo_revert_verdict(record.as_ref(), row["sha256"].as_str().unwrap(), row["writeMs"].as_u64().unwrap(), row["nowMs"].as_u64().unwrap(), row["windowSeconds"].as_u64().unwrap(), row["held"].as_bool().unwrap());
        let name = match verdict { EchoVerdict::Publish => "publish", EchoVerdict::Hold => "hold", EchoVerdict::Restore => "restore" };
        assert_eq!(name, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn the_rejudge_of_stranded_heads_follows_the_shared_vectors() {
    assert_eq!((rejudge_policy("waitMilliseconds"), rejudge_policy("passPauseMilliseconds"), rejudge_policy("paths")), (600_000, 300_000, 1024));
    for row in fixture()["rejudgeVerdicts"].as_array().unwrap() {
        let candidates: Vec<(String, bool)> = row["candidates"].as_array().unwrap().iter().map(|item| (item["hlc"].as_str().unwrap().to_owned(), item["present"].as_bool().unwrap())).collect();
        let got = rejudge_verdict(row["headHlc"].as_str().unwrap(), row["headPresent"].as_bool().unwrap(), row["waitedMs"].as_u64().unwrap(), &candidates);
        let (verdict, adopt) = match got { Rejudged::Keep => ("keep", None), Rejudged::Wait => ("wait", None), Rejudged::Lost => ("lost", None), Rejudged::Adopt(hlc) => ("adopt", Some(hlc)) };
        assert_eq!(verdict, row["verdict"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(adopt.as_deref(), row["adopt"].as_str(), "{}", row["name"]);
    }
}

#[test]
fn committed_ancestors_and_git_blobs_follow_the_shared_vectors() {
    assert_eq!(ancestry_policy(), AncestryPolicy { enabled: true, max_commits: 256, paths: 4096, refs: vec!["refs/heads/main".to_owned(), "HEAD".to_owned()] });
    for row in fixture()["gitBlobs"].as_array().unwrap() {
        assert_eq!(git_blob_id(row["text"].as_str().unwrap().as_bytes()), row["blob"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["ancestorPuts"].as_array().unwrap() {
        let ancestors: Vec<&str> = row["ancestors"].as_array().unwrap().iter().map(|item| item.as_str().unwrap()).collect();
        let held = ancestor_put_holds(row["head"].as_str().unwrap(), row["sha256"].as_str().unwrap(), row["base"].as_str(), row["blob"].as_str().unwrap(), &|blob| ancestors.contains(&blob), row["reassert"].as_bool().unwrap());
        assert_eq!(if held { "hold" } else { "apply" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn rings_and_jumps_follow_the_shared_vectors() {
    assert_eq!((ring_depth(), ring_paths(), ring_saved(), ring_save_seconds()), (12, 100_000, 20_000, 30));
    assert_eq!(ring_push(&["a".to_owned(), "b".to_owned(), "c".to_owned()], "d", 3), vec!["b", "c", "d"]);
    for row in fixture()["ringVerdicts"].as_array().unwrap() {
        let ring: Vec<String> = row["ring"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        let held = ring_holds(&ring, row["head"].as_str().unwrap(), row["sha256"].as_str().unwrap(), row["base"].as_str());
        assert_eq!(if held { "hold" } else { "apply" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    assert_eq!(kept_clash_older_policy(), "head-stays");
    assert_eq!(crate::kept_reapply_mode(), "own-only");
    for row in fixture()["keptClashes"].as_array().unwrap() {
        assert_eq!(kept_clash_verdict(row["merge"].as_str().unwrap(), row["applied"].as_str().unwrap(), row["known"].as_str().unwrap(), row["burst"].as_bool().unwrap(), row["older"].as_bool().unwrap(), row["olderPolicy"].as_str().unwrap()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    let (files, window) = crate::kept_burst_policy();
    for row in fixture()["keptBursts"].as_array().unwrap() {
        let stamps: Vec<u64> = row["stampsMs"].as_array().unwrap().iter().map(|stamp| stamp.as_u64().unwrap()).collect();
        let reapplied: Vec<bool> = row["reapplied"].as_array().unwrap().iter().map(|flag| flag.as_bool().unwrap()).collect();
        let members: Vec<bool> = row["members"].as_array().unwrap().iter().map(|flag| flag.as_bool().unwrap()).collect();
        let own: Vec<bool> = row.get("own").and_then(|list| list.as_array()).map(|list| list.iter().map(|flag| flag.as_bool().unwrap()).collect()).unwrap_or_default();
        assert_eq!(crate::kept_burst(&stamps, &reapplied, &own, files, window), members, "{}", row["name"]);
    }
    for row in fixture()["putBases"].as_array().unwrap() {
        assert_eq!(crate::put_base_verdict(row["head"].as_str().unwrap(), row["baseGiven"].as_bool().unwrap(), row["sameContent"].as_bool().unwrap(), row["headOwn"].as_bool().unwrap(), row["keptRow"].as_bool().unwrap(), row["sawDelete"].as_bool().unwrap()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["runContinuities"].as_array().unwrap() {
        assert_eq!(crate::applied_run_continuous(row["seenMs"].as_u64(), row["watchingSinceMs"].as_u64().unwrap(), row["jumpMs"].as_u64()), row["continuous"].as_bool().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["keptReapplies"].as_array().unwrap() {
        let journal: Vec<(String, Option<String>)> = row["journal"].as_array().unwrap().iter().map(|each| (each["hlc"].as_str().unwrap().to_owned(), each["sha256"].as_str().map(str::to_owned))).collect();
        assert_eq!(crate::kept_reapply(&journal, row["origin"].as_str().unwrap(), row["sha256"].as_str().unwrap(), row["mode"].as_str().unwrap()), row["reapplied"].as_bool().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["replays"].as_array().unwrap() {
        assert_eq!(replay_verdict(row["base"].as_str(), row["head"].as_str().unwrap(), row["git"].as_str().unwrap()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["keptEdits"].as_array().unwrap() {
        assert_eq!(kept_edit_verdict(row["headOrigin"].as_str().unwrap(), row["origin"].as_str().unwrap(), row["headMs"].as_u64().unwrap(), row["firstSeenMs"].as_u64(), row["mtimeMs"].as_u64().unwrap(), row["sameContent"].as_bool().unwrap(), 120, 1775575189000), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["fileBeforeApplies"].as_array().unwrap() {
        assert_eq!(file_before_apply(row["headOrigin"].as_str().unwrap(), row["origin"].as_str().unwrap(), row["headMs"].as_u64().unwrap(), row["rowMtimeMs"].as_u64(), row["mtimeMs"].as_u64().unwrap()), row["verdict"].as_bool().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["contentFirstSeen"].as_array().unwrap() {
        let journal: Vec<(String, Option<String>)> = row["journal"].as_array().unwrap().iter().map(|event| (event["hlc"].as_str().unwrap().to_owned(), event["sha256"].as_str().map(str::to_owned))).collect();
        let start = content_first_seen(&journal, row["sha256"].as_str().unwrap());
        assert_eq!(start.as_deref(), row["start"].as_str(), "{}", row["name"]);
        let ms = |hlc: &str| hlc.split('-').next().unwrap().parse::<u64>().unwrap();
        let moment = start.as_deref().map_or(u64::MAX, ms).min(ms(row["baseHlc"].as_str().unwrap()));
        assert_eq!(if stale_base_is_stale(Some(moment), row["mtimeMs"].as_u64().unwrap(), 120, 1775575189000) { "stale" } else { "publish" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["publishBases"].as_array().unwrap() {
        let earlier: Vec<String> = row["earlier"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        assert_eq!(publish_base_verdict(row["head"].as_str(), row["base"].as_str(), row["sha256"].as_str().unwrap(), &earlier, row["headApplied"].as_bool().unwrap(), row["fileBeforeHead"].as_bool().unwrap(), row["merge"].as_str().unwrap()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["blindPuts"].as_array().unwrap() {
        let journal: Vec<(String, Option<String>, Option<bool>)> = row["journal"].as_array().unwrap().iter().map(|event| (event["hlc"].as_str().unwrap().to_owned(), event["sha256"].as_str().map(str::to_owned), event["executable"].as_bool())).collect();
        assert_eq!(blind_put_verdict(&journal, row["sha256"].as_str().unwrap(), row["base"].as_str(), row["executable"].as_bool()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    assert_eq!(stale_writer_grace_seconds(), 900);
    for row in fixture()["staleWriters"].as_array().unwrap() {
        let ring: Vec<String> = row["ring"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        assert_eq!(row["graceSeconds"].as_u64().unwrap(), stale_writer_grace_seconds(), "{}", row["name"]);
        let held = stale_writer_holds(&ring, row["head"].as_str().unwrap(), row["sha256"].as_str().unwrap(), row["base"].as_str(), row["headAgeSeconds"].as_i64().unwrap(), row["graceSeconds"].as_u64().unwrap());
        assert_eq!(if held { "hold" } else { "apply" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["absentHeads"].as_array().unwrap() {
        assert_eq!(absent_head_verdict(row["operation"].as_str().unwrap(), row["admitted"].as_bool().unwrap(), row["blobPresent"].as_bool().unwrap()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["releaseVerdicts"].as_array().unwrap() {
        let ring: Vec<String> = row["ring"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        let held = held_stays_held(&ring, row["head"].as_str(), row["sha256"].as_str().unwrap(), row["base"].as_str(), row["chain"].as_bool().unwrap());
        assert_eq!(if held { "hold" } else { "release" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["lineageRelations"].as_array().unwrap() {
        let chain: Vec<String> = row["chain"].as_array().unwrap().iter().map(|each| each.as_str().unwrap().to_owned()).collect();
        let got = match lineage_relation(&chain, row["applied"].as_str(), row["base"].as_str()) { Relation::Same => "same", Relation::Behind => "behind", Relation::Ahead => "ahead" };
        assert_eq!(got, row["relation"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["baseGuards"].as_array().unwrap() {
        let relation = match row["relation"].as_str().unwrap() { "same" => Relation::Same, "behind" => Relation::Behind, _ => Relation::Ahead };
        let got = base_guard_verdict(row["local"].as_str(), row["applied"].as_str(), row["base"].as_str(), row["incoming"].as_str(), relation, row["published"].as_bool().unwrap(), row["staleTree"].as_bool().unwrap());
        let word = match got { BaseGuard::Same => "same", BaseGuard::Apply => "apply", BaseGuard::SetBack => "set-back", BaseGuard::Diverged => "diverged", BaseGuard::StaleBase => "stale-base", BaseGuard::LocalDeleted => "local-deleted" };
        assert_eq!(word, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    let limits = &fixture()["setLimits"];
    let number = |key: &str| limits[key].as_u64().unwrap();
    for row in fixture()["setVerdicts"].as_array().unwrap() {
        let count = |key: &str| row[key].as_u64().unwrap();
        let got = set_verdict(count("size"), count("missing"), count("conflicts"), count("superseded"), count("foreign"), count("ageSeconds"), count("hlcAgeSeconds"), row["vetoed"].as_bool().unwrap(), number("waitSeconds"), number("abandonSeconds"), number("horizonSeconds"));
        let word = match got { SetVerdict::Release => "release", SetVerdict::Conflict => "conflict", SetVerdict::Wait => "wait", SetVerdict::Escalate => "escalate", SetVerdict::Abandon => "abandon", SetVerdict::Veto => "veto", SetVerdict::Apply => "apply" };
        assert_eq!(word, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["setPlans"].as_array().unwrap() {
        let files: Vec<(String, u64)> = row["files"].as_array().unwrap().iter().map(|file| (file["path"].as_str().unwrap().to_owned(), file["bytes"].as_u64().unwrap())).collect();
        let (sets, unmarked) = set_plan(&files, number("minMembers") as usize, number("maxMembers") as usize, number("maxBytes"));
        let names = |rows: &Value| -> Vec<String> { rows.as_array().unwrap().iter().map(|each| each.as_str().unwrap().to_owned()).collect() };
        assert_eq!(sets, row["sets"].as_array().unwrap().iter().map(names).collect::<Vec<_>>(), "{}", row["name"]);
        assert_eq!(unmarked, names(&row["unmarked"]), "{}", row["name"]);
    }
    assert_eq!(SET_WAIT_SECONDS, fixture()["setLimits"]["waitSeconds"].as_u64().unwrap());
    for row in fixture()["rebaselineEdits"].as_array().unwrap() {
        let applied = row["applied"].as_object().map(|each| (each["hlc"].as_str().unwrap(), each["mtimeMs"].as_f64().unwrap()));
        let got = rebaseline_edit_verdict(row["markerAtMs"].as_u64(), row["mtimeMs"].as_f64().unwrap(), applied, row["headHlc"].as_str(), row["published"].as_bool().unwrap());
        assert_eq!(got, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["rebaselineVerdicts"].as_array().unwrap() {
        let got = rebaseline_verdict(row["active"].as_bool().unwrap(), row["caughtUp"].as_bool().unwrap(), row["head"].as_str().unwrap(), row["same"].as_bool().unwrap());
        assert_eq!(got, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["driftAudits"].as_array().unwrap() {
        let flag = |key: &str| row[key].as_bool().unwrap();
        let got = drift_audit_verdict(flag("same"), flag("pending"), flag("held"), row["ageSeconds"].as_u64().unwrap(), row["quietSeconds"].as_u64().unwrap());
        assert_eq!(got, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["driftAuditStarves"].as_array().unwrap() {
        let got = drift_audit_starved(row["lastMs"].as_u64(), row["nowMs"].as_u64().unwrap(), row["starveSeconds"].as_u64().unwrap());
        assert_eq!(if got { "run" } else { "wait" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    assert_eq!(drift_audit_bound("starveSeconds"), 60);
    for row in fixture()["driftAuditDues"].as_array().unwrap() {
        let got = drift_audit_due(row["startedMs"].as_u64(), row["running"].as_bool().unwrap(), row["nowMs"].as_u64().unwrap(), row["cycleSeconds"].as_u64().unwrap());
        assert_eq!(got, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["staleHoldReleases"].as_array().unwrap() {
        let got = stale_hold_release_verdict(row["ageSeconds"].as_u64().unwrap(), row["rebaselining"].as_bool().unwrap(), row["releaseSeconds"].as_u64().unwrap());
        assert_eq!(got, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    assert_eq!(drift_audit_bound("holdReleaseSeconds"), 21600);
    assert!(drift_audit_bound("proofSeconds") > 0);
    assert_eq!(drift_audit_policy()["cycleSeconds"].as_u64(), Some(3600));
    assert!(drift_audit_bound("sliceMilliseconds") <= 1000 && drift_audit_bound("quietSeconds") > echo_revert_window_seconds());
    for row in fixture()["registerLagVerdicts"].as_array().unwrap() {
        let got = register_lag_verdict(row["manifestLive"].as_u64().unwrap(), row["files"].as_u64().unwrap(), row["queue"].as_u64().unwrap());
        assert_eq!(got, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["publishGrounds"].as_array().unwrap() {
        let got = publish_ground_verdict(row["sealed"].as_bool().unwrap(), row["basis"].as_str().unwrap(), row["manifestRows"].as_u64().unwrap(), row["missing"].as_u64().unwrap(), row["extra"].as_u64().unwrap(), row["files"].as_u64().unwrap());
        assert_eq!(got, row["reason"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["liftResyncVerdicts"].as_array().unwrap() {
        let record = row["record"].as_object().map(|record| (record["hlc"].as_str().unwrap(), record["retired"].as_bool().unwrap()));
        assert_eq!(lift_resync_verdict(record, row["done"].as_str()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture()["jumpVerdicts"].as_array().unwrap() {
        let leftover = jump_leftover(row["jumpMs"].as_u64(), row["mtimeMs"].as_u64().unwrap());
        assert_eq!(if leftover { "leftover" } else { "publish" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn stale_bases_follow_the_shared_vectors() {
    assert_eq!((stale_base_slack_seconds(), stale_base_floor_milliseconds()), (120, 1_775_575_189_000));
    for row in fixture()["staleBases"].as_array().unwrap() {
        let stale = stale_base_is_stale(row["baseHlcMs"].as_u64(), row["mtimeMs"].as_u64().unwrap(), row["slackSeconds"].as_u64().unwrap(), row["floorMilliseconds"].as_u64().unwrap());
        assert_eq!(if stale { "stale" } else { "publish" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn stale_contents_follow_the_shared_vectors() {
    for row in fixture()["staleContents"].as_array().unwrap() {
        let earlier: Vec<String> = row["earlier"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        let stale = stale_content_is_stale(&earlier, row["predecessor"].as_str().unwrap(), row["sha256"].as_str().unwrap(), row["headSha256"].as_str(), row["base"].as_str());
        assert_eq!(if stale { "stale" } else { "keep" }, row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn publish_gates_follow_the_shared_vectors() {
    assert_eq!(minimum_publish_code(), 3);
    assert!(current_publish_code() >= minimum_publish_code());
    assert_eq!(publish_check_seconds(), 30);
    for row in fixture()["publishGates"].as_array().unwrap() {
        let observation = match row["observation"]["state"].as_str().unwrap() { "unreadable" => PublishObservation::Unreadable, "missing" => PublishObservation::Missing, _ => PublishObservation::Attested(row["observation"]["level"].as_u64()) };
        let verdict = publish_gate_verdict(observation, row["floor"].as_u64().unwrap(), row["wasHeld"].as_bool().unwrap_or(false), row["fallback"].as_bool().unwrap_or(false));
        assert_eq!((verdict.admit, verdict.reason), (row["admit"].as_bool().unwrap(), row["reason"].as_str().unwrap()), "{}", row["name"]);
    }
}

#[test]
fn retired_puts_follow_the_shared_vectors() {
    for row in fixture()["retiredPuts"].as_array().unwrap() {
        let record = row["retirement"].as_object().map(|each| (each["hlc"].as_str().unwrap(), each["retired"].as_bool().unwrap()));
        let verdict = retired_put_verdict(record, row["hlc"].as_str().unwrap(), row["pathHadHead"].as_bool().unwrap());
        assert_eq!((verdict.admit, verdict.reason), (row["admit"].as_bool().unwrap(), row["reason"].as_str().unwrap()), "{}", row["name"]);
    }
}

#[test]
fn held_puts_follow_the_shared_vectors() {
    for row in fixture()["heldPuts"].as_array().unwrap() {
        let head = row["head"].as_object().map(|each| (each["hlc"].as_str().unwrap(), each["sha256"].as_str().unwrap()));
        assert_eq!(held_put_verdict(row["heldHlc"].as_str().unwrap(), row["heldSha256"].as_str(), head), row["verdict"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(held_fast_forward(row["base"].as_str(), row["headAtHold"].as_str()), row["fastForward"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn a_set_gate_record_is_judged_by_the_shared_vectors() {
    for row in fixture()["setGateRecords"].as_array().unwrap() {
        assert_eq!(set_gate_verdict(row["text"].as_str(), row["required"].as_bool().unwrap()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn an_incoming_put_never_overwrites_a_local_edit_without_keeping_it_by_the_shared_vectors() {
    for row in fixture()["incomingFates"].as_array().unwrap() {
        assert_eq!(incoming_fate(row["differs"].as_bool().unwrap(), row["same"].as_bool().unwrap(), row["base"].as_bool().unwrap(), row["older"].as_bool().unwrap()), row["fate"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn the_order_of_events_decides_whether_content_is_earlier_or_newer_than_the_head() {
    for row in fixture()["contentOrders"].as_array().unwrap() {
        let puts = row["puts"].as_array().unwrap().iter().map(|put| (put[0].as_str().unwrap(), put[1].as_str()));
        assert_eq!(super::content_order(puts, row["headHlc"].as_str().unwrap(), row["sha256"].as_str().unwrap()), row["order"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn an_unproven_revert_to_known_content_is_stale_by_the_shared_vectors() {
    for row in fixture()["unprovenReverts"].as_array().unwrap() {
        let register = row["row"].as_object().map(|each| (each["mtimeMs"].as_u64().unwrap(), each["seenMs"].as_u64()));
        assert_eq!(unproven_revert_is_stale(row["head"].as_str(), row["sha256"].as_str().unwrap(), row["known"].as_bool().unwrap(), register, row["fileMtimeMs"].as_u64().unwrap(), row["resumed"].as_bool().unwrap()), row["stale"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn an_unpublished_local_edit_is_judged_by_the_shared_vectors_and_the_bound_of_the_policy() {
    let (bound, repeat, watched, _, log) = unpublished_edit_policy();
    assert!(bound > 0 && repeat >= bound && watched > 0 && log.ends_with(".jsonl"));
    for row in fixture()["unpublishedEdits"].as_array().unwrap() {
        assert_eq!(row["boundMs"].as_u64().unwrap(), bound, "{}", row["name"]);
        assert_eq!(unpublished_edit_verdict(row["local"].as_str().unwrap(), row["winner"].as_str(), row["winnerMs"].as_u64(), row["localMtimeMs"].as_u64().unwrap(), row["firstSeenMs"].as_u64(), row["nowMs"].as_u64().unwrap(), row["boundMs"].as_u64().unwrap()), row["verdict"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn probation_puts_and_the_retirement_watch_follow_the_shared_vectors() {
    for row in fixture()["probationPuts"].as_array().unwrap() {
        let record = row["retirement"].as_object().map(|each| (each["hlc"].as_str().unwrap(), each["retired"].as_bool().unwrap(), each["probationUntilMs"].as_u64()));
        let verdict = probation_put_verdict(record, row["nowMs"].as_u64().unwrap(), row["hlc"].as_str().unwrap(), row["head"].as_str(), row["sha256"].as_str(), row["base"].as_str(), row["baseHeld"].as_bool().unwrap(), row["guarded"].as_bool().unwrap_or(false));
        assert_eq!((verdict.admit, verdict.reason), (row["admit"].as_bool().unwrap(), row["reason"].as_str().unwrap()), "{}", row["name"]);
    }
    for row in fixture()["breachAuthority"].as_array().unwrap() {
        let verdict = breach_authority_verdict(row["retired"].as_bool().unwrap(), row["syncComplete"].as_bool().unwrap());
        assert_eq!(verdict, (row["authority"].as_bool().unwrap(), row["reason"].as_str().unwrap()), "{}", row["name"]);
    }
    for row in fixture()["retirementWatch"].as_array().unwrap() {
        let record = &row["record"];
        let attestation = row["attestation"].as_object().map(|each| LiftEvidence { wall_ms: each["wallMs"].as_u64().unwrap(), incoming: each["incoming"].as_u64(), publish_code: each["publishCode"].as_u64(), sync: each["sync"].as_bool(), expected: each["expected"].as_u64(), daemon_digest: each["daemonDigest"].as_str().map(str::to_owned), stage: each["stage"].as_str().map(str::to_owned) });
        let head = LiftHead { expected: row["head"]["expected"].as_u64(), daemon_digest: row["head"]["daemonDigest"].as_str().map(str::to_owned) };
        let verdict = retirement_watch(record["retired"].as_bool().unwrap(), record["autoLift"].as_bool().unwrap(), record["breach"].as_bool().unwrap_or(false), record["wallMs"].as_u64().unwrap(), attestation.as_ref(), &head, row["nowMs"].as_u64().unwrap());
        for language in ["en", "de"] { assert!(lift_reason_text(row["reason"].as_str().unwrap(), language).is_some_and(|text| text.len() > 8), "{} {}", row["name"], language); }
        assert_eq!(verdict.map(|()| "lift").unwrap_or("keep"), row["expect"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(verdict.err().unwrap_or("ok"), row["reason"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn new_path_puts_follow_the_shared_vectors() {
    for row in fixture()["newPathPuts"].as_array().unwrap() {
        let verdict = new_path_put_verdict(row["held"].as_bool().unwrap(), row["head"].as_bool().unwrap(), row["tombstone"].as_bool().unwrap());
        assert_eq!((verdict.admit, verdict.reason), (row["publish"].as_bool().unwrap(), row["reason"].as_str().unwrap()), "{}", row["name"]);
    }
}

#[test]
fn the_boot_source_decides_whether_fallback_code_runs() {
    for (source, fallback) in [("last-good", true), ("snapshot", true), ("store", true), ("worktree", false), ("", false)] {
        assert_eq!(fallback_code_of(source), fallback, "{source}");
    }
}

#[test]
fn a_held_batch_is_judged_against_the_head_the_batch_left_like_the_typescript_twin() {
    for case in fixture()["heldBatches"].as_array().unwrap() {
        let heads: std::collections::HashMap<String, String> = case["heads"].as_object().unwrap().iter().map(|(path, sha)| (path.clone(), sha.as_str().unwrap().to_owned())).collect();
        let events: Vec<HeldBatchEvent> = case["events"].as_array().unwrap().iter().map(|event| HeldBatchEvent { path: event["path"].as_str().unwrap().to_owned(), put: event["operation"] == "put", sha256: event["sha256"].as_str().map(str::to_owned), base: event["base"].as_str().map(str::to_owned) }).collect();
        let expected: Vec<bool> = case["released"].as_array().unwrap().iter().map(|flag| flag.as_bool().unwrap()).collect();
        assert_eq!(held_batch_released(&|path| heads.get(path).cloned(), &events), expected, "{}", case["name"]);
    }
}

#[test]
fn the_open_set_vectors_hold() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/🧳️open-sets.json")).unwrap();
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let list = |value: &Value| value.as_array().unwrap().iter().map(text).collect::<Vec<String>>();
    for case in vectors["records"].as_array().unwrap() {
        let events: Vec<(String, String)> = case["events"].as_array().unwrap().iter().map(|row| (text(&row[0]), text(&row[1]))).collect();
        let events: Vec<(&str, &str)> = events.iter().map(|row| (row.0.as_str(), row.1.as_str())).collect();
        let differing = list(&case["differing"]);
        let got = open_set_record(Some(&case["open"]).filter(|open| !open.is_null()), &events, &list(&case["waiting"]), &list(&case["held"]), &|path| differing.iter().any(|each| each == path));
        assert_eq!(got.unwrap_or(Value::Null), case["expected"], "{}", case["name"]);
    }
    for case in vectors["holds"].as_array().unwrap() {
        let queued: Vec<(String, String)> = case["queued"].as_array().unwrap().iter().map(|row| (text(&row[0]), text(&row[1]))).collect();
        let queued: Vec<(&str, &str)> = queued.iter().map(|row| (row.0.as_str(), row.1.as_str())).collect();
        assert_eq!(open_set_held(&case["record"], case["released"].as_u64().unwrap() as usize, &queued), list(&case["expected"]), "{}", case["name"]);
    }
}
