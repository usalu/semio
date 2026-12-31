import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const directory = dirname(fileURLToPath(import.meta.url));
const root = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust");
const fixture = JSON.parse(readFileSync(join(root, "journal.fixture.json"), "utf8"));
const number = (value) => Number.isInteger(value) ? value + ".0" : String(value);
const position = (value) => "Position{x:" + number(value.x) + ",y:" + number(value.y) + ",z:" + number(value.z) + "}";
const quote = JSON.stringify;
const directivity = (value) => "Directivity::" + (value === "cardioid" ? "Cardioid" : "Omni");
const sourceFields = (value) => ",heading:" + number(value.heading) + ",directivity:" + directivity(value.directivity);
const change = (value) => {
  switch (value.type) {
    case "setReceiverHeading": return "Change::SetReceiverHeading{ id:" + quote(value.id) + ".into(),heading:" + number(value.heading) + "}";
    case "setSourceDirectivity": return "Change::SetSourceDirectivity{id:" + quote(value.id) + ".into(),heading:" + number(value.heading) + ",directivity:" + directivity(value.directivity) + "}";
    case "setAirAbsorption": return "Change::SetAirAbsorption{relative_humidity:" + number(value.relativeHumidity) + ",air_absorption:" + value.airAbsorption + "}";
    case "setTemperature": return "Change::SetTemperature{temperature:" + number(value.temperature) + "}";
    case "setAbsorption": return "Change::SetAbsorption{boundary:Boundary::" + value.boundary[0].toUpperCase() + value.boundary.slice(1) + ",coefficients:[" + value.coefficients.map(number).join(",") + "]}";
    case "addSource": return "Change::AddSource{source:Source{id:" + quote(value.source.id) + ".into(),position:" + position(value.source.position) + ",power:" + number(value.source.power) + sourceFields(value.source) + "}}";
    case "moveReceiver": return "Change::MoveReceiver{id:" + quote(value.id) + ".into(),position:" + position(value.position) + "}";
    default: throw new Error("Unsupported fixture change: " + value.type);
  }
};
const initial = fixture.initialScene;
const boundaries = ["left", "right", "front", "back", "floor", "ceiling"].map((key) => "[" + initial.room.boundaries[key].map(number).join(",") + "]").join(",");
const sources = initial.sources.map((value) => "Source{id:" + quote(value.id) + ".into(),position:" + position(value.position) + ",power:" + number(value.power) + sourceFields(value) + "}").join(",");
const receivers = initial.receivers.map((value) => "Receiver{id:" + quote(value.id) + ".into(),position:" + position(value.position) + ",heading:" + number(value.heading) + "}").join(",");
let code = "#[path = " + quote(join(root, "src", "lib.rs")) + "] mod acoustic;\npub use acoustic::*;\nuse acoustic::journal::*;\n#[test] fn fixture(){let scene=Scene{room:Room{width:" + number(initial.room.width) + ",depth:" + number(initial.room.depth) + ",height:" + number(initial.room.height) + ",temperature:" + number(initial.room.temperature) + ",relative_humidity:" + number(initial.room.relativeHumidity) + ",air_absorption:" + initial.room.airAbsorption + ",boundaries:[" + boundaries + "]},sources:vec![" + sources + "],receivers:vec![" + receivers + "]};let mut state=State::new(scene).unwrap();";
for (const step of fixture.steps) code += "let e=decide(&state,&Command{expected_revision:" + step.command.expectedRevision + ",change:" + change(step.command.change) + "}).unwrap();assert_eq!(e.revision," + step.event.revision + ");state=apply(&state,&e).unwrap();";
code += "assert_eq!(state.revision," + fixture.expected.revision + ");assert_eq!(state.scene.sources.len()," + fixture.expected.sourceCount + ");assert_eq!(state.scene.receivers[0].position," + position(fixture.expected.receiverPosition) + ");assert_eq!(state.scene.room.temperature," + number(fixture.expected.temperature) + ");assert_eq!(state.scene.receivers[0].heading," + number(fixture.expected.receiverHeading) + ");assert_eq!(state.scene.sources[0].heading," + number(fixture.expected.sourceHeading) + ");assert_eq!(state.scene.sources[0].directivity," + directivity(fixture.expected.sourceDirectivity) + ");assert_eq!(state.scene.room.relative_humidity," + number(fixture.expected.relativeHumidity) + ");assert_eq!(state.scene.room.air_absorption," + fixture.expected.airAbsorption + ");}";
const output = join(directory, "🗑️generated");
mkdirSync(output, { recursive: true });
writeFileSync(join(output, "journal-fixture.rs"), code);
