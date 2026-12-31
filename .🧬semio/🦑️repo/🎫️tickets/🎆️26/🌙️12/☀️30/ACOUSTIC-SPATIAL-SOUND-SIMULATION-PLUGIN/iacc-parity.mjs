import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { analyzeBinauralCorrelation } from "../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/binaural-correlation.mjs";

const root = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust");
const fixture = await Bun.file(resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/binaural-correlation.fixture.json")).json();
const number = (n) => Number.isInteger(n) && Math.abs(n) < 1e21 ? n + ".0" : String(n);
const expectation = (peak) => peak ? "Some((" + number(peak.coefficient) + "," + number(peak.lagSeconds) + "))" : "None";
const cases = fixture.cases.map((input, index) => {
  const values = [input.left, input.right].map((pulses) => {
    const samples = new Float64Array(input.frames);
    for (const [frame, value] of pulses) samples[frame] = value;
    return samples;
  });
  const result = analyzeBinauralCorrelation(...values, input.sampleRate, input.onsetSeconds);
  const bands = result.bands.map((band) => {
    const frequency = band.frequencyHz === null ? "None" : "Some(" + band.frequencyHz + ")";
    return "(" + [frequency, expectation(band.early), expectation(band.late), expectation(band.full)].join(",") + ")";
  });
  const assignments = (ear, pulses) => pulses.map(([frame, value]) => `    ${ear}[${frame}] = ${number(value)};`).join("\n");
  return `
#[test]
#[allow(unused_mut)]
fn shared_${index}() {
    let mut left = vec![0.0; ${input.frames}];
    let mut right = vec![0.0; ${input.frames}];
${assignments("left",input.left)}
${assignments("right",input.right)}
    let result = correlation::analyze(&left, &right, ${number(input.sampleRate)}, ${number(input.onsetSeconds)}).unwrap();
    assert_eq!(result.onset_seconds, ${number(result.onsetSeconds)});
    assert_eq!(result.duration_seconds, ${number(result.durationSeconds)});
    let expected = [${bands.join(",\n")}];
    assert_eq!(result.bands.len(), expected.len());
    for (band, (frequency, early, late, full)) in result.bands.iter().zip(expected) {
        assert_eq!(band.frequency_hz, frequency);
        close(band.early.as_ref(), early);
        close(band.late.as_ref(), late);
        close(band.full.as_ref(), full);
    }
}
`;
}).join("\n");

const output = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(output, {recursive:true});
const folder = await mkdtemp(join(output,"iacc-parity-"));
try {
  const source = join(folder,"iacc.rs");
  const runner = join(folder, process.platform === "win32" ? "iacc.exe" : "iacc");
  await writeFile(source,`#[path=${JSON.stringify(join(root,"src","lib.rs"))}] mod acoustic;
pub use acoustic::*;
use acoustic::binaural_correlation as correlation;
fn close(actual: Option<&correlation::CorrelationPeak>, expected: Option<(f64, f64)>) {
    match (actual, expected) {
        (Some(a), Some((score, lag))) => {
            assert!((a.coefficient - score).abs() <= 1e-8, "{:?} vs {score}", a.coefficient);
            assert!((a.lag_seconds - lag).abs() <= 1e-12, "{:?} vs {lag}", a.lag_seconds);
        }
        (None, None) => {}
        other => panic!("{other:?}"),
    }
}
${cases}`);
  const compile = Bun.spawn(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","--test",source,"-o",runner],{stdout:"inherit",stderr:"inherit"});
  if (await compile.exited !== 0) throw new Error("Native IACC fixture compile failed");
  process.exitCode = await Bun.spawn([runner],{stdout:"inherit",stderr:"inherit"}).exited;
} finally {
  await rm(folder,{recursive:true,force:true});
}
