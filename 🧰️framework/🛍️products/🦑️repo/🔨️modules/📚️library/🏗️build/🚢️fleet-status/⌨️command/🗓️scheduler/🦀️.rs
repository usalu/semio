//! 🗓️ Fleet scheduler detail projected from the scheduler owner's snapshot.
use super::{duration, policy, text};
use serde_json::{json, Value};

fn job(source: &Value) -> Option<Value> {
    let mut row = json!({});
    for key in ["key", "class", "priority", "depth", "agents", "tickets", "reserveMegabytes"] {
        row[key] = source.get(key)?.clone();
    }
    for key in ["position", "progress", "stopping"] {
        if let Some(value) = source.get(key) {
            row[key] = value.clone();
        }
    }
    row["waitedSeconds"] = json!(source["waitedMs"].as_u64()? / 1000);
    if let Some(run) = source["runMs"].as_u64() {
        row["runSeconds"] = json!(run / 1000);
    }
    Some(row)
}

fn index(name: &str) -> Option<u32> {
    name.parse::<u32>().ok().filter(|n| *n < u32::MAX && n.to_string() == name)
}

pub(crate) fn project(snapshot: &Value) -> Option<Value> {
    let running = snapshot["running"].as_array()?;
    let queued = snapshot["queued"].as_array()?;
    let limit = policy()["runs"]["maximumRows"].as_u64()? as usize;
    let shared = running.iter().chain(queued).try_fold(0i64, |sum, row| sum.checked_add(row["tickets"].as_i64()?.checked_sub(1)?))?;
    let jobs = running.iter().chain(queued).take(limit).map(job).collect::<Option<Vec<_>>>()?;
    let mut owners: Vec<_> = snapshot["perAgentShare"].as_object()?.iter().collect();
    owners.sort_by(|(a, _), (b, _)| match (index(a), index(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        _ => a.encode_utf16().cmp(b.encode_utf16()),
    });
    let agents = owners.into_iter().map(|(name, row)| {
        Some(json!({"agent":name,"running":row["running"],"queued":row["queued"],"served":row["served"],"percent":(row["share"].as_f64()?*100.).round() as u64}))
    }).collect::<Option<Vec<_>>>()?;
    let longest = queued.iter().filter_map(|row| row["waitedMs"].as_u64()).max().unwrap_or_default() / 1000;
    Some(
        json!({"budgetMegabytes":snapshot["hostBudgetMegabytes"],"reservedMegabytes":snapshot["reservedMegabytes"],"running":running.len(),"queued":queued.len(),
        "waiting":queued.len(),"longestWaitSeconds":longest,"sharedTickets":shared,"jobs":jobs,"agents":agents}),
    )
}

fn message(language: &str, key: &str, values: &Value) -> Option<String> {
    let fields = values.as_object()?.iter().map(|(k, v)| (k.as_str(), v.as_str().map_or_else(|| v.to_string(), str::to_owned))).collect::<Vec<_>>();
    Some(text(language, key, &fields.iter().map(|(k, v)| (*k, v.as_str())).collect::<Vec<_>>()))
}

pub(crate) fn render(value: &Value, language: &str) -> Option<String> {
    let say = |key: &str, values: &Value| message(language, key, values);
    let waited = value["longestWaitSeconds"].as_u64()?;
    let longest = if waited > 0 { say("scheduler.longest", &json!({"waited":duration(language,waited)}))? } else { String::new() };
    let mut lines = vec![say(
        "scheduler",
        &json!({"running":value["running"],"queued":value["queued"],"reserved":value["reservedMegabytes"],"budget":value["budgetMegabytes"],"shared":value["sharedTickets"],"longest":longest}),
    )?];
    let limit = policy()["queues"]["maximumWaitersShown"].as_u64()? as usize;
    let jobs = value["jobs"].as_array()?;
    for queued in [false, true] {
        for row in jobs.iter().filter(|job| job.get("position").is_some() == queued).take(limit) {
            let agents = row["agents"].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?.join(",");
            let mut fields = row.clone();
            fields["agents"] = json!(agents);
            fields["reserve"] = row["reserveMegabytes"].clone();
            let key = if queued {
                fields["waited"] = json!(duration(language, row["waitedSeconds"].as_u64()?));
                "scheduler.queued"
            } else {
                fields["run"] = json!(duration(language, row["runSeconds"].as_u64().unwrap_or_default()));
                fields["progress"] = json!(if row["progress"].is_object() { say("scheduler.progress", &row["progress"])? } else { String::new() });
                fields["stopping"] = json!(if row["stopping"] == true { text(language, "scheduler.stopping", &[]) } else { String::new() });
                "scheduler.run"
            };
            lines.push(say(key, &fields)?);
        }
    }
    for agent in value["agents"].as_array()?.iter().take(limit) {
        lines.push(say("scheduler.agent", agent)?);
    }
    Some(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fleet_section_matches_shared_snapshot() {
        let case: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let data = project(&case["snapshot"]).unwrap();
        for field in ["running", "queued", "waiting", "sharedTickets", "longestWaitSeconds"] {
            assert_eq!(data[field], case["expected"][field]);
        }
        let shares: Vec<_> = data["agents"].as_array().unwrap().iter().map(|row| &row["percent"]).collect();
        assert_eq!(json!(shares), case["expected"]["percent"]);
        assert_eq!(data["jobs"][0]["runSeconds"], 7200);
        for language in ["en", "de"] {
            let display = render(&data, language).unwrap();
            assert!(display.contains("link") && display.contains("build") && display.contains("test"));
            for prefix in case["expected"]["prefixes"][language].as_array().unwrap() {
                assert!(display.lines().any(|line| line.starts_with(prefix.as_str().unwrap())), "{display}");
            }
        }
    }
}
