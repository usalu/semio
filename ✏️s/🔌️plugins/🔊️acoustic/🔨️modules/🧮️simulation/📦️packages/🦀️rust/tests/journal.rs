use semio_acoustic_simulation::{Directivity, Position, Receiver, Room, Scene, Source, BOUNDARIES};
use semio_acoustic_simulation::journal::{apply, decide, Boundary, Change, Command, State};
use serde_json::Value;

fn position(value: &Value) -> Position {
    Position { x: value["x"].as_f64().unwrap(), y: value["y"].as_f64().unwrap(), z: value["z"].as_f64().unwrap() }
}

fn directivity(value: &Value) -> Directivity {
    match value.as_str().unwrap() {
        "omni" => Directivity::Omni,
        "cardioid" => Directivity::Cardioid,
        other => panic!("unexpected directivity {other}"),
    }
}

fn source(value: &Value) -> Source {
    Source { id:value["id"].as_str().unwrap().into(), position:position(&value["position"]), power:value["power"].as_f64().unwrap(), heading:value["heading"].as_f64().unwrap(), directivity:directivity(&value["directivity"]) }
}

#[test]
fn shared_json_fixture_replays() {
    let fixture: Value = serde_json::from_str(include_str!("../journal.fixture.json")).unwrap();
    let initial = &fixture["initialScene"];
    let room = &initial["room"];
    let boundaries = std::array::from_fn(|i| std::array::from_fn(|j| room["boundaries"][BOUNDARIES[i]][j].as_f64().unwrap()));
    let sources = initial["sources"].as_array().unwrap().iter().map(source).collect();
    let receivers = initial["receivers"].as_array().unwrap().iter().map(|value| Receiver { id:value["id"].as_str().unwrap().into(), position:position(&value["position"]), heading:value["heading"].as_f64().unwrap() }).collect();
    let scene = Scene { room:Room { width:room["width"].as_f64().unwrap(), depth:room["depth"].as_f64().unwrap(), height:room["height"].as_f64().unwrap(), temperature:room["temperature"].as_f64().unwrap(), relative_humidity:room["relativeHumidity"].as_f64().unwrap(), air_absorption:room["airAbsorption"].as_bool().unwrap(), boundaries }, sources, receivers };
    let mut state = State::new(scene).unwrap();
    assert_eq!(state.revision, fixture["initialRevision"].as_u64().unwrap());
    for step in fixture["steps"].as_array().unwrap() {
        let input = &step["command"];
        let value = &input["change"];
        let change = match value["type"].as_str().unwrap() {
            "setTemperature" => Change::SetTemperature { temperature:value["temperature"].as_f64().unwrap() },
            "setAbsorption" => Change::SetAbsorption {
                boundary: match value["boundary"].as_str().unwrap() { "left" => Boundary::Left, _ => panic!("unexpected boundary") },
                coefficients: std::array::from_fn(|i| value["coefficients"][i].as_f64().unwrap()),
            },
            "addSource" => Change::AddSource { source:source(&value["source"]) },
            "setSourceDirectivity" => Change::SetSourceDirectivity { id:value["id"].as_str().unwrap().into(), heading:value["heading"].as_f64().unwrap(), directivity:directivity(&value["directivity"]) },
            "setAirAbsorption" => Change::SetAirAbsorption { relative_humidity:value["relativeHumidity"].as_f64().unwrap(), air_absorption:value["airAbsorption"].as_bool().unwrap() },
            "moveReceiver" => Change::MoveReceiver { id:value["id"].as_str().unwrap().into(), position:position(&value["position"]) },
            "setReceiverHeading" => Change::SetReceiverHeading { id:value["id"].as_str().unwrap().into(), heading:value["heading"].as_f64().unwrap() },
            other => panic!("unexpected change {other}"),
        };
        let event = decide(&state, &Command { expected_revision:input["expectedRevision"].as_u64().unwrap(), change }).unwrap();
        assert_eq!(event.revision, step["event"]["revision"].as_u64().unwrap());
        state = apply(&state, &event).unwrap();
    }
    assert_eq!(state.revision, fixture["expected"]["revision"].as_u64().unwrap());
    assert_eq!(state.scene.sources.len(), fixture["expected"]["sourceCount"].as_u64().unwrap() as usize);
    assert_eq!(state.scene.room.temperature, fixture["expected"]["temperature"].as_f64().unwrap());
    assert_eq!(state.scene.receivers[0].position, position(&fixture["expected"]["receiverPosition"]));
    assert_eq!(state.scene.receivers[0].heading, fixture["expected"]["receiverHeading"].as_f64().unwrap());
    assert_eq!(state.scene.sources[0].heading, fixture["expected"]["sourceHeading"].as_f64().unwrap());
    assert_eq!(state.scene.sources[0].directivity, directivity(&fixture["expected"]["sourceDirectivity"]));
    assert_eq!(state.scene.room.relative_humidity, fixture["expected"]["relativeHumidity"].as_f64().unwrap());
    assert_eq!(state.scene.room.air_absorption, fixture["expected"]["airAbsorption"].as_bool().unwrap());
}
