//! 📬️ Verifies ordered output and cancellation on downstream closure.
use super::*;
use std::cell::Cell;

struct Closed;
impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::ErrorKind::BrokenPipe.into()) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn public_inventory_stops_resolving_when_the_reader_closes() {
    let case: Value = serde_json::from_str(include_str!("emission.json")).unwrap();
    let rows = case["rows"].as_array().unwrap();
    let mut bytes = Vec::new();
    json_rows(&mut bytes, rows.iter().cloned()).unwrap();
    assert_eq!(bytes, case["pretty"].as_str().unwrap().as_bytes());
    let visited = Cell::new(0);
    let error = json_rows(&mut Closed, rows.iter().cloned().inspect(|_| visited.set(visited.get() + 1))).unwrap_err();
    assert_eq!(format!("{:?}", error.kind()), case["closedSink"]["error"].as_str().unwrap());
    assert!(visited.get() <= case["closedSink"]["maximumRowsVisited"].as_u64().unwrap(), "resolved {} rows", visited.get());
}

#[test]
fn public_inventory_preserves_the_projected_json_bytes() {
    let fixture: Value = serde_json::from_str(include_str!("emission.json")).unwrap();
    let case = &fixture["projection"];
    let entry = &case["entry"];
    let observed = &case["resolution"];
    let command = serde_json::from_value::<String>(observed["command"].clone()).unwrap();
    for present in [true, false] {
        let resolved = Resolution {
            command: present.then(|| Command {
                path: command.clone(),
                prefix: serde_json::from_value(observed["prefix"].clone()).unwrap(),
                suffix: serde_json::from_value(observed["suffix"].clone()).unwrap(),
            }),
            source: observed["source"].as_str().unwrap().to_owned(),
            pin: observed["pin"].clone(),
        };
        let row = row(entry, resolved, serde_json::from_value(observed["tried"].clone()).unwrap());
        let mut expected = entry.clone();
        expected.as_object_mut().unwrap().extend(observed.as_object().unwrap().clone());
        if !present {
            expected["command"] = Value::Null;
            expected["prefix"] = serde_json::json!([]);
            expected["suffix"] = serde_json::json!([]);
        }
        assert_eq!(serde_json::to_vec_pretty(&row).unwrap(), serde_json::to_vec_pretty(&expected).unwrap());
    }
}
