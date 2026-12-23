use super::*;
use std::collections::BTreeSet;

struct Port<'a> {
    scenario: &'a DslValue,
    calls: Vec<String>,
    watching: BTreeSet<String>,
}

fn parse(source: &str) -> DslValue {
    semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON")
}

fn sorted(value: &DslValue) -> DslValue {
    match value {
        DslValue::Array(values) => DslValue::Array(values.iter().map(sorted).collect()),
        DslValue::Object(entries) => {
            let mut entries: Vec<_> = entries.iter().map(|(key, value)| (key.clone(), sorted(value))).collect();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            DslValue::Object(entries)
        }
        other => other.clone(),
    }
}

fn flag(scenario: &DslValue, key: &str) -> bool {
    scenario.get(key).and_then(DslValue::as_bool) == Some(true)
}

fn field<'a>(value: &'a DslValue, key: &str) -> &'a str {
    value.get(key).and_then(DslValue::as_str).unwrap_or_default()
}

fn snapshot(artifact: &DslValue, revision: &str) -> DslValue {
    object([("artifact", artifact.clone()), ("revision", text(revision)), ("content", object([("n", DslValue::uint(1))]))])
}

impl ArtifactAccessPortV1 for Port<'_> {
    fn kinds(&mut self) -> Result<DslValue, ArtifactRefusalV1> {
        self.calls.push("kinds".to_string());
        Ok(DslValue::Array(vec![DslValue::String("s.note.note".to_string())]))
    }

    fn list(&mut self, _space_id: Option<&str>) -> Result<DslValue, ArtifactRefusalV1> {
        self.calls.push("list".to_string());
        if flag(self.scenario, "failing") {
            return Err(ArtifactRefusalV1 { code: "unavailable".to_string(), reason: None });
        }
        Ok(DslValue::Array(vec![object([("artifactId", text("x")), ("kind", text("k")), ("name", text("X"))])]))
    }

    fn describe(&mut self, artifact: Option<&DslValue>, kind: Option<&str>) -> Result<DslValue, ArtifactRefusalV1> {
        self.calls.push(format!("describe:{}", artifact.map_or(kind.unwrap_or_default(), |artifact| field(artifact, "artifactId"))));
        Ok(self.scenario.get("replies").and_then(DslValue::as_array).and_then(|replies| replies.first()).and_then(|reply| reply.get("value")).cloned().unwrap_or(DslValue::Null))
    }

    fn read(&mut self, artifact: &DslValue, watch: Option<&str>) -> Result<DslValue, ArtifactRefusalV1> {
        let id = field(artifact, "artifactId").to_string();
        self.calls.push(format!("read:{id}"));
        if flag(self.scenario, "closed") {
            return Err(ArtifactRefusalV1 { code: "unavailable".to_string(), reason: Some("closed".to_string()) });
        }
        match watch {
            Some(key) => {
                self.watching.insert(key.to_string());
            }
            None => self.calls.push(format!("stop:{id}")),
        }
        Ok(snapshot(artifact, "r1"))
    }

    fn stop(&mut self, key: &str) {
        self.watching.remove(key);
    }

    fn may_write(&mut self, write: &DslValue) -> bool {
        field(write, "artifactId") != "locked"
    }

    fn write(&mut self, writes: &[DslValue], progress: &mut dyn FnMut(usize, usize)) -> Result<Vec<DslValue>, ArtifactRefusalV1> {
        self.calls.push(format!("write:{}", writes.iter().map(|write| field(write, "mutationId")).collect::<Vec<_>>().join(",")));
        progress(writes.len(), writes.len());
        Ok(writes.iter().map(|write| object([("mutationId", text(field(write, "mutationId"))), ("artifactId", text("new")), ("revision", text("r1"))])).collect())
    }
}

#[test]
fn answers_the_shared_fixtures() {
    let fixtures = parse(include_str!("🧫️fixtures/🔣️.json"));
    for scenario in fixtures.get("cases").and_then(DslValue::as_array).expect("cases") {
        let name = field(scenario, "name");
        let request = scenario.get("request").expect("request");
        let capabilities: Vec<String> = scenario.get("capabilities").and_then(DslValue::as_array).expect("capabilities").iter().filter_map(DslValue::as_str).map(str::to_string).collect();
        let mut port = Port { scenario, calls: Vec::new(), watching: BTreeSet::new() };
        let offered = scenario.get("port").and_then(DslValue::as_bool) != Some(false);
        let payload = semio_framework_pack_json::to_json_string(request).into_bytes();
        let mut replies = answer_artifact_request_v1(&payload, "p:1", &capabilities, offered.then_some(&mut port as &mut dyn ArtifactAccessPortV1));
        for revision in scenario.get("changes").and_then(DslValue::as_array).unwrap_or_default() {
            replies.push(artifact_succeeded_v1(field(request, "requestId"), field(request, "responseAction"), snapshot(request.get("artifact").expect("artifact"), revision.as_str().expect("revision"))));
        }
        let actual: Vec<DslValue> = replies.iter().map(|reply| sorted(&reply.args)).collect();
        let expected: Vec<DslValue> = scenario.get("replies").and_then(DslValue::as_array).expect("replies").iter().map(sorted).collect();
        assert_eq!(actual, expected, "{name}");
        let calls: Vec<&str> = scenario.get("calls").and_then(DslValue::as_array).expect("calls").iter().filter_map(DslValue::as_str).collect();
        assert_eq!(port.calls, calls, "{name}");
        assert_eq!(port.watching.len() as u64, scenario.get("watching").and_then(DslValue::as_u64).unwrap_or(0), "{name}");
    }
}

#[test]
fn declares_the_schema_constants() {
    let schema = parse(include_str!("../🧬️schema/🔣️.json"));
    let constants = schema.get("const").expect("const");
    assert_eq!(field(constants, "topic"), ARTIFACT_REQUEST_TOPIC_V1);
    assert_eq!(constants.get("maximumRequestBytes").and_then(DslValue::as_u64), Some(MAXIMUM_REQUEST_BYTES as u64));
    assert_eq!(constants.get("maximumWrites").and_then(DslValue::as_u64), Some(MAXIMUM_WRITES as u64));
}
