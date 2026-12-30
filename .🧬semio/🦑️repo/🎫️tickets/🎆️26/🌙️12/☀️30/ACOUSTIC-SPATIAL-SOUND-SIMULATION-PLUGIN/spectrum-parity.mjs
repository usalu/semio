import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const web = resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const engine = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/src/frequency_response.rs");
const { analyzeFrequencyResponse } = await import(pathToFileURL(join(web, "frequency-response.mjs")));
const { cases } = JSON.parse(await readFile(join(web, "frequency-response.fixture.json"), "utf8"));
const decimal = (n) => Number.isInteger(n) && Math.abs(n) < 1e21 ? n + ".0" : String(n);
const option = (n) => n === null ? "None" : "Some(" + decimal(n) + ")";
const tests = cases.map((fixture, index) => {
  const channels = [fixture.left, fixture.right].map((taps) => {
    const samples = new Float64Array(fixture.frames);
    for (const { index, value } of taps) samples[index] = value;
    return samples;
  });
  const result = analyzeFrequencyResponse(...channels, fixture.sampleRate);
  const apply = (name, taps) => taps.map(({ index, value }) => `${name}[${index}] = ${decimal(value)};`).join(" ");
  const bands = result.bands.map(({ frequencyHz, leftDb, rightDb }) => `(${decimal(frequencyHz)}, ${option(leftDb)}, ${option(rightDb)})`).join(",\n");
  return `
#[test]
fn shared_case_${index}() {
    let mut left = vec![0.0; ${fixture.frames}];
    let mut right = vec![0.0; ${fixture.frames}];
    left[0] = 0.0; right[0] = 0.0;
    ${apply("left", fixture.left)}
    ${apply("right", fixture.right)}
    let result = frequency_response::analyze(&left, &right, ${decimal(fixture.sampleRate)}).unwrap();
    assert_eq!(result.sample_rate, ${decimal(result.sampleRate)});
    assert_eq!(result.resolution_hz, ${decimal(result.resolutionHz)});
    let expected = [${bands}];
    assert_eq!(result.bands.len(), expected.len());
    for (band, (frequency, left, right)) in result.bands.iter().zip(expected) {
        assert!((band.frequency_hz - frequency).abs() < 1e-10);
        close(band.left_db, left);
        close(band.right_db, right);
    }
}
`;
}).join("\n");
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "spectrum-parity-"));
try {
  const source = join(folder, "spectrum-parity.rs");
  const executable = join(folder, process.platform === "win32" ? "spectrum-parity.exe" : "spectrum-parity");
  await writeFile(source, `#[path=${JSON.stringify(engine)}] mod frequency_response;
fn close(actual: Option<f64>, expected: Option<f64>) {
    match (actual, expected) {
        (Some(a), Some(b)) => assert!((a - b).abs() < 1e-8, "{a} != {b}"),
        pair => assert_eq!(pair.0, pair.1),
    }
}
${tests}`);
  const compiler = Bun.spawn(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test", source, "-o", executable], { stdout: "inherit", stderr: "inherit" });
  if (await compiler.exited !== 0) throw new Error("Native shared spectrum fixture did not compile");
  process.exitCode = await Bun.spawn([executable], { stdout: "inherit", stderr: "inherit" }).exited;
} finally {
  await rm(folder, { recursive: true, force: true });
}
