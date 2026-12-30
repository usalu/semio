import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const web = resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const engine = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/src/lib.rs");
const { modePressureSlice, roomModes } = await import(pathToFileURL(join(web, "modes.mjs")));
const { cases } = JSON.parse(await readFile(join(web, "modes.fixture.json"), "utf8"));
const decimal = (n) => Number.isInteger(n) ? n + ".0" : String(n);
const nativeKind = { axial: "Axial", tangential: "Tangential", oblique: "Oblique" };
const tests = cases.map((fixture, index) => {
  const [width, depth, height] = fixture.dimensions;
  const room = { width, depth, height, temperature: fixture.temperature };
  const expected = roomModes(room, fixture.ceilingHz);
  const assertions = expected.modes.map((mode, i) => `
    assert_eq!(native.modes[${i}].indices, [${mode.indices.join(", ")}]);
    assert_eq!(native.modes[${i}].kind, modes::ModeKind::${nativeKind[mode.kind]});
    assert!((native.modes[${i}].frequency_hz - ${decimal(mode.frequencyHz)}).abs() < 1e-10);`).join("\n");
  return `
#[test]
fn shared_case_${index}() {
    let room = Room {
        width: ${decimal(width)}, depth: ${decimal(depth)}, height: ${decimal(height)},
        temperature: ${decimal(fixture.temperature)}, relative_humidity: 50.0, air_absorption: false, boundaries: [[0.0; 6]; 6],
    };
    let native = modes::room_modes(&room, ${decimal(fixture.ceilingHz)}).unwrap();
    assert_eq!(native.modes.len(), ${expected.modes.length});
    assert_eq!(native.truncated, ${expected.truncated});
    ${assertions}
}
`;
}).join("\n");
const { cases: sliceCases } = JSON.parse(await readFile(join(web, "mode-pressure.fixture.json"), "utf8"));
const pressures = sliceCases.map((fixture, index) => {
  const [width, depth, height] = fixture.dimensions;
  const { indices, columns, rows } = fixture;
  const prediction = modePressureSlice({ width, depth, height }, indices, fixture.height, columns, rows);
  const samples = prediction.values.map(decimal).join(", ");
  return `
#[test]
fn shared_pressure_slice_${index}() {
    let room = Room {
        width: ${decimal(width)}, depth: ${decimal(depth)}, height: ${decimal(height)},
        temperature: 20.0, relative_humidity: 50.0, air_absorption: false, boundaries: [[0.0; 6]; 6],
    };
    let slice = modes::mode_pressure_slice(&room, [${indices.join(", ")}], ${decimal(fixture.height)}, ${columns}, ${rows}).unwrap();
    assert_eq!(slice.indices, [${indices.join(", ")}]);
    assert_eq!(slice.height, ${decimal(fixture.height)});
    assert_eq!((slice.columns, slice.rows), (${columns}, ${rows}));
    assert_eq!(slice.values.len(), ${columns * rows});
    for (actual, expected) in slice.values.iter().zip([${samples}]) {
        assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
    }
}
`;
}).join("\n");
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "modes-parity-"));
try {
  const source = join(folder, "modes-parity.rs");
  const executable = join(folder, process.platform === "win32" ? "modes-parity.exe" : "modes-parity");
  await writeFile(source, `#[path=${JSON.stringify(engine)}] mod acoustic;
pub use acoustic::*;
${tests}
${pressures}`);
  const compiler = Bun.spawn(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test", source, "-o", executable], { stdout: "inherit", stderr: "inherit" });
  if (await compiler.exited !== 0) throw new Error("Native shared modes fixture did not compile");
  const run = Bun.spawn([executable], { stdout: "inherit", stderr: "inherit" });
  process.exitCode = await run.exited;
} finally {
  await rm(folder, { recursive: true, force: true });
}
