import { execFileSync } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const operation = process.argv[2];
const directory = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const executable = join(directory, process.platform === "win32" ? "acoustic-parity.exe" : "acoustic-parity");
if (operation === "verify") {
  execFileSync(executable, { stdio: "inherit" });
  process.exit();
}
if (operation !== "prepare") throw new Error("Use prepare or verify.");

const owner = resolve("✏️s/🔌️plugins/🔊️acoustic");
const web = join(owner, "🎛️apps", "acoustic");
const native = join(owner, "🔨️modules", "🧮️simulation", "📦️packages", "🦀️rust", "src", "lib.rs");
const { simulate, coverageRow } = await import(pathToFileURL(join(web, "engine.mjs")));
const { scene } = JSON.parse(await readFile(join(web, "scene.fixture.json"), "utf8"));
const geometry = JSON.parse(await readFile(join(web, "geometry.fixture.json"), "utf8")).cases.map(({ source, receiver }) => {
  const input = structuredClone(scene);
  input.sources[0].position = source;
  input.receivers[0].position = receiver;
  return input;
});
const asymmetrical = structuredClone(scene);
asymmetrical.room.boundaries.left = [0.01, 0.1, 0.2, 0.7, 0.99, 1];
asymmetrical.room.boundaries.floor = [0.01, 0.5, 0.8, 0.7, 0.99, 1];
asymmetrical.sources.push({ id: "alternate-source", position: { x: 9, y: 1, z: 2 }, power: 3.2, heading: 0, directivity: "omni" });
asymmetrical.receivers.push({ id: "alternate-receiver", position: { x: 1, y: 6, z: 1 }, heading: -135 });
const lossless = structuredClone(asymmetrical);
for (const absorption of Object.values(lossless.room.boundaries)) absorption[0] = 0;
const absorbed = structuredClone(scene);
for (const absorption of Object.values(absorbed.room.boundaries)) absorption.fill(1);
const warm = structuredClone(asymmetrical);
warm.room.temperature = 40;
const directional = JSON.parse(await readFile(join(web, "directivity.fixture.json"), "utf8")).cases.map((item) => {
  const input = structuredClone(scene);
  Object.assign(input.sources[0], { position: item.source, heading: item.heading, directivity: item.directivity });
  input.receivers[0].position = item.receiver;
  return input;
});
const wet = structuredClone(warm); Object.assign(wet.room, { width: 40, relativeHumidity: 90, airAbsorption: true });
const dry = structuredClone(wet); dry.room.relativeHumidity = 10;
const strings = JSON.stringify;
const number = (value) => (Number.isInteger(value) ? `${value}.0` : String(value));
const optional = (value) => (value === null ? "None" : `Some(${number(value)})`);
const array = (values) => `[${values.join(", ")}]`;
const position = ({ x, y, z }) => `Position { x: ${number(x)}, y: ${number(y)}, z: ${number(z)} }`;
const parameters = ["clarity50", "clarity80", "definition50", "directToReverberant", "centreTime", "edt", "t20", "t30"];
const nativeNames = ["clarity50", "clarity80", "definition50", "direct_to_reverberant", "centre_time", "edt", "t20", "t30"];
const check = (actual, expected) => `near(${actual}, ${number(expected)});`;
const checkOptional = (actual, expected) => `near_optional(${actual}, ${optional(expected)});`;
function checksForCase(input, index) {
  const { room, sources, receivers } = input;
  const expected = simulate(input);
  const positionMember = (item) => `id: ${strings(item.id)}.into(), position: ${position(item.position)}`;
  const source = `Scene {
    room: Room {
      width: ${number(room.width)}, depth: ${number(room.depth)}, height: ${number(room.height)}, temperature: ${number(room.temperature)}, relative_humidity: ${number(room.relativeHumidity)}, air_absorption: ${room.airAbsorption},
      boundaries: ${array(Object.values(room.boundaries).map((absorption) => array(absorption.map(number))))},
    },
    sources: vec!${array(sources.map((item) => `Source { ${positionMember(item)}, power: ${number(item.power)}, heading: ${number(item.heading)}, directivity: Directivity::${item.directivity === "cardioid" ? "Cardioid" : "Omni"} }`))},
    receivers: vec!${array(receivers.map((item) => `Receiver { ${positionMember(item)}, heading: ${number(item.heading)} }`))},
  }`;
  const lines = [
    `let scene = ${source}; let projected = simulate(&scene).unwrap();`,
    check("projected.volume", expected.volume),
    check("projected.surface_area", expected.surfaceArea),
    check("projected.speed_of_sound", expected.speedOfSound),
    `assert_eq!(projected.pairs.len(), ${expected.pairs.length});`,
  ];
  for (const [i, band] of expected.bands.entries()) {
    lines.push(check(`projected.bands[${i}].absorption_area`, band.absorptionArea));
    lines.push(check(`projected.bands[${i}].air_attenuation_db_per_meter`, band.airAttenuationDbPerMeter));
    lines.push(checkOptional(`projected.bands[${i}].rt60`, band.rt60));
    lines.push(checkOptional(`projected.bands[${i}].eyring_rt60`, band.eyringRt60));
  }
  for (const [i, pair] of expected.pairs.entries()) {
    lines.push(`let pair = &projected.pairs[${i}];`, check("pair.direct.distance", pair.direct.distance), check("pair.direct.energy", pair.direct.energy), check("pair.direct.delay", pair.direct.delay));
    lines.push(check("pair.receiver_heading", pair.receiverHeading));
    for (const [j, key] of parameters.entries()) lines.push(checkOptional(`pair.${nativeNames[j]}`, pair[key]));
    for (const [j, band] of pair.metricsByBand.entries()) {
      lines.push(check(`pair.late[${j}].energy`, pair.late[j].energy));
      for (const [k, key] of parameters.entries()) lines.push(checkOptional(`pair.metrics_by_band[${j}].${nativeNames[k]}`, band[key]));
    }
    lines.push(`assert_eq!(pair.reflections.len(), ${pair.reflections.length});`);
    for (const [j, path] of pair.reflections.entries()) {
      lines.push(check(`pair.reflections[${j}].distance`, path.distance), check(`pair.reflections[${j}].energy`, path.energy), check(`pair.reflections[${j}].delay`, path.delay));
      lines.push(`assert_eq!(pair.reflections[${j}].order, ${path.order});`);
      lines.push(`assert_eq!(pair.reflections[${j}].boundaries, ${array(path.boundaries.map(strings))});`);
      for (const [k, point] of path.points.entries()) {
        for (const axis of ["x", "y", "z"]) lines.push(check(`pair.reflections[${j}].points[${k}].${axis}`, point[axis]));
      }
      for (const axis of ["x", "y", "z"]) lines.push(check(`pair.reflections[${j}].direction.${axis}`, path.direction[axis]));
    }
  }
  const grid = { height: 1.5, columns: 3, rows: 2 };
  for (const row of [0, 1]) {
    const sourceId = input.sources[0].id;
    const points = coverageRow(input, sourceId, grid, row);
    lines.push(`let grid = CoverageGrid { height: 1.5, columns: 3, rows: 2 };`);
    lines.push(`let samples = coverage_row(&scene, ${strings(sourceId)}, &grid, ${row}).unwrap();`);
    lines.push(`assert_eq!(samples.len(), ${points.length});`);
    for (const [i, point] of points.entries()) {
      for (const axis of ["x", "y"]) lines.push(check(`samples[${i}].${axis}`, point[axis]));
      for (const [field, native] of [
        ["relativeDirectLevel", "relative_direct_level"],
        ["directToReverberant", "direct_to_reverberant"],
        ["clarity50", "clarity50"],
      ]) {
        lines.push(checkOptional(`samples[${i}].${native}`, point[field]));
      }
    }
  }
  return `#[test]\nfn shared_scene_${index}() {\n${lines.join("\n")}\n}`;
}

await mkdir(directory, { recursive: true });
await writeFile(
  join(directory, "native-parity.rs"),
  `#[path = ${strings(native)}]
mod acoustic;
pub use acoustic::*;

fn near(got: f64, expected: f64) {
    assert!((got - expected).abs() <= 1e-10 * expected.abs().max(1.0), "{got} != {expected}");
}

fn near_optional(got: Option<f64>, expected: Option<f64>) {
    match (got, expected) {
        (Some(got), Some(expected)) => near(got, expected),
        (None, None) => {},
        other => panic!("unequal optional values: {other:?}"),
    }
}

${[scene, asymmetrical, lossless, absorbed, warm, wet, dry, ...geometry, ...directional].map(checksForCase).join("\n\n")}
`,
);
