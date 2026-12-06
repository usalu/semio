//! 🧪️ Verifies the neutral probe and bounded receipt laws through the reusable projection.
use super::*;

#[test]
fn registered_tool_capture_matches_neutral_receipts() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in cases {
        let expected = row["expected"].as_str().map(|value| (value, row["firstLine"] == true));
        let mut main = false;
        let result = project(expected, |key| match key {
            "outputLimit" => "limit {bytes}".into(),
            "failed" => "failed {status}".into(),
            _ => panic!("unexpected diagnostic"),
        }, |stage| {
            let frame = match stage { Stage::Probe => &row["probe"], Stage::Main => { main = true; &row["main"] } };
            Ok(frame.is_object().then(|| Evidence {
                exit: frame["exit"].as_i64().map(|code| code as i32), child_signal: None,
                timed_out: frame["timedOut"] == true, overflow: frame["overflow"] == true,
                stdout: frame["stdout"].as_str().unwrap_or_default().as_bytes().to_vec(),
                stderr: frame["stderr"].as_str().unwrap_or_default().as_bytes().to_vec(),
            }))
        });
        assert_eq!(main, row["main"].is_object(), "{row}");
        if let Some(error) = row["error"].as_str() { assert_eq!(result.unwrap_err(), error); }
        else {
            let outcome = result.unwrap();
            RESULT.validate_json(&outcome).unwrap();
            assert_eq!(serde_json::from_str::<Value>(&outcome).unwrap(), row["result"]);
        }
    }
}

#[test]
fn expected_go_probe_applies_actual_granted_jobs_only(){
    let cases:serde_json::Value=serde_json::from_str(include_str!("admission.json")).unwrap();
    for row in cases.as_array().unwrap(){
        let tool=row["tool"].as_str().unwrap();
        let inherited=row["inherited"].as_str().map(str::to_owned);
        let selected=super::probe_jobs_environment(tool,row["expectedProbe"]==true);
        if selected.is_some(){assert_eq!(selected,Some("GOMAXPROCS"));}
        let actual=selected.map(|_|row["jobs"].as_u64().unwrap().to_string()).or(inherited);
        assert_eq!(actual.as_deref(),row["expected"].as_str(),"{row}");
    }
}
