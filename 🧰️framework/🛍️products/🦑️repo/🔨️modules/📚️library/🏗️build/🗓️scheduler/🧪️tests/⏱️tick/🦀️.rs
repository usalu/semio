use super::*;
#[test]
fn owner_liveness_matches_shared_scenarios() {
    let suite: Value = serde_json::from_str(include_str!("../🫀️silent-alive/🔣️.json")).unwrap();
    for row in suite["cases"].as_array().unwrap() {
        let owner = match row["owner"].as_str() { Some("gone") => Owner::Gone, Some("queued") => Owner::Queued, Some("alive") => Owner::Alive, Some("stopped") => Owner::Stopped, _ => Owner::Unknown };
        assert_eq!(number(&policy()["heartbeatTimeoutMs"]), number(&row["timeout"]));
        assert_eq!(number(&policy()["liveSilenceMs"]), number(&row["live"]));
        assert_eq!(due(row["awake"].as_u64().map_or(number(&row["age"]), |ago| ago.min(number(&row["age"]))), owner, row["load"].as_f64(), number(&row["timeout"]), number(&row["live"]), number(&row["grace"]), row["stopped"].as_u64().unwrap_or_else(|| number(&policy()["stoppedSilenceMs"]))), row["lost"].as_bool().unwrap(), "{row}");
        let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
        let request = json!({"id":"t","agent":"a","workspace":"w","class":"plan","priority":"interactive","depth":0,"key":"k","estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1},"process":{"pid":123,"start":"fixture"}});
        store::apply(policy(), &mut state, &json!({"type":"submitted","at":0,"jobId":"job","request":request})).unwrap();
        store::apply(policy(), &mut state, &json!({"type":"started","at":0,"jobId":"job","runner":"t","reserveMegabytes":1})).unwrap();
        let mut events = Vec::new();
        apply(policy(), &mut state, &mut events, number(&row["age"]), 4096, Some(4096), false, &|_| None, &|_| owner, row["load"].as_f64(), row["awake"].as_u64().map(|ago| number(&row["age"]) - ago)).unwrap();
        assert_eq!(events.iter().any(|event| event["type"] == "lost"), row["lost"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn extra_planning_admission_matches_scenarios() {
    let suite: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in suite["scenarios"].as_array().unwrap().iter().filter(|row| matches!(text(&row["id"]), "one-plan-beyond-compile-slots" | "additional-plan-still-needs-host-memory" | "aged-head-backfill-yields" | "aged-head-strict-reservation" | "light-backfill-beside-blocked-top-head" | "light-backfill-never-delays-head")) {
        let jobs = row["jobs"].as_array().unwrap();
        let budget = number(&row["budgetMegabytes"]);
        let mut merged = policy().clone();
        for (name, value) in row["policy"].as_object().into_iter().flatten() { merged[name.as_str()] = value.clone(); }
        let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
        let mut arrivals: BTreeSet<_> = jobs.iter().flat_map(|job| std::iter::once(number(&job["at"])).chain(job["topAt"].as_u64())).collect();
        let mut running = std::collections::BTreeMap::new();
        let mut starts = Vec::new();
        while let Some(at) = arrivals.pop_first() {
            let completed: Vec<_> = running.iter().filter(|(_, end)| **end == at).map(|(id, _)| *id).collect();
            for id in completed {
                store::apply(&merged, &mut state, &json!({"type":"completed","at":at,"jobId":id,"exit":"ok"})).unwrap();
                running.remove(id);
            }
            for job in jobs.iter().filter(|job| number(&job["at"]) == at) {
                let id = text(&job["ticket"]);
                let request = json!({"id":id,"agent":job["agent"],"workspace":"fixture","class":job["class"].as_str().unwrap_or("compile"),
                    "priority":job["priority"],"depth":job["depth"],"key":job["key"],"estimate":{"class":"fixture","floorMegabytes":0,
                    "learnedPeakMegabytes":job["peakMegabytes"],"limitMegabytes":job["peakMegabytes"]}});
                store::apply(&merged, &mut state, &json!({"type":"submitted","at":at,"jobId":id,"request":request})).unwrap();
            }
            for job in jobs.iter().filter(|job| job["topAt"].as_u64() == Some(at)) {
                store::apply(&merged, &mut state, &json!({"type":"prioritized","at":at,"jobId":text(&job["ticket"]),"priority":"top"})).unwrap();
            }
            let mut events = Vec::new();
            apply(&merged, &mut state, &mut events, at, budget, Some(16_384), false, &|_| None, &|_| Owner::Unknown, None, None).unwrap();
            for event in events.iter().filter(|event| event["type"] == "started") {
                let job = jobs.iter().find(|job| job["ticket"] == event["runner"]).unwrap();
                let id = text(&job["ticket"]);
                let end = at + number(&job["durationMs"]);
                starts.push(json!([id, at]));
                running.insert(id, end);
                arrivals.insert(end);
            }
        }
        assert_eq!(json!(starts), row["starts"], "{}", row["id"]);
    }
}

#[test]
fn warden_pause_lifecycle_matches_the_scenario() {
    let suite: Value = serde_json::from_str(include_str!("../⏸️pause/🧫️.json")).unwrap();
    let seen = suite["lastSeen"].as_u64().unwrap();
    for row in suite["cases"].as_array().unwrap() {
        let at = row["at"].as_u64().unwrap();
        let subject = json!({"pid":12345,"start":"actual start"});
        let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
        let request = json!({"id":"ticket","agent":"test","workspace":"fixture","class":"plan","priority":"interactive",
            "depth":0,"key":"job","estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1},"process":subject});
        store::apply(policy(), &mut state, &json!({"type":"submitted","at":seen,"jobId":"job","request":request})).unwrap();
        assert_eq!(state["jobs"]["job"]["tickets"]["ticket"]["process"], subject);
        let mut events = Vec::new();
        apply(policy(), &mut state, &mut events, seen, 4096, Some(4096), false, &|_| None, &|_| Owner::Unknown, None, None).unwrap();
        if row["cancelled"] == true {
            store::apply(policy(), &mut state, &json!({"type":"cancelled","at":seen+1,"ticket":"ticket"})).unwrap();
        }
        events.clear();
        apply(policy(), &mut state, &mut events, at, 4096, Some(4096), false, &|identity| {
            assert_eq!(identity, &subject);
            warden_pause::timing(&row["pause"])
        }, &|_| Owner::Unknown, None, None).unwrap();
        assert_eq!(events.iter().any(|event| matches!(event["type"].as_str(),Some("lost"|"completed"))),
            row["lost"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn unknown_memory_defers_reservations_in_the_shared_scenario() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../💾️store/memory.json")).unwrap();
    let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
    for row in rows {
        let at = number(&row["at"]);
        for event in row["events"].as_array().unwrap() {
            let id = text(&event["id"]);
            let scheduler_event = match text(&event["kind"]) {
                "cancel" => json!({"type":"cancelled","at":at,"ticket":id}),
                "complete" => json!({"type":"completed","at":at,"jobId":id,"exit":"ok"}),
                "submit" => {
                    let reserve = number(&event["reserveMegabytes"]);
                    let class = if reserve == 0 { "plan" } else { "compile" };
                    let request = json!({"id":id,"agent":id,"workspace":"fixture","class":class,"priority":"agent","depth":0,"key":id,
                        "estimate":{"class":"fixture","floorMegabytes":0,"learnedPeakMegabytes":reserve,"limitMegabytes":reserve}});
                    json!({"type":"submitted","at":at,"jobId":id,"request":request})
                }
                other => panic!("unexpected fixture event {other}"),
            };
            store::apply(policy(), &mut state, &scheduler_event).unwrap();
        }
        apply(policy(), &mut state, &mut Vec::new(), at, 8192, row["availableMegabytes"].as_u64(), false,
            &|_| None, &|_| Owner::Unknown, None, None).unwrap();
        for status in ["queued", "running"] {
            let actual: BTreeSet<_> = state["jobs"].as_object().unwrap().iter()
                .filter_map(|(id, job)| (job["status"] == status).then_some(id)).collect();
            assert_eq!(json!(actual), row[status], "{status} at {at}");
        }
    }
}
