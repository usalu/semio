import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { analyzeBinauralCorrelation } from "../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/binaural-correlation.mjs";

const root = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust");
const fixture = await Bun.file(resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/binaural-correlation.fixture.json")).json();
const number = (n) => Number.isInteger(n) && Math.abs(n) < 1e21 ? n + ".0" : String(n);
const exportFixture = await Bun.file(resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/binaural-correlation-export.fixture.json")).json();
const outputBands = exportFixture.result.bands.map((band) => {
  const peak = (value) => value ? "Some(correlation::CorrelationPeak { coefficient: " + number(value.coefficient) + ", lag_seconds: " + number(value.lagSeconds) + " })" : "None";
  return "correlation::CorrelationBand { frequency_hz: " + (band.frequencyHz === null ? "None" : "Some(" + band.frequencyHz + ")") +
    ", early: " + peak(band.early) + ", late: " + peak(band.late) + ", full: " + peak(band.full) + " }";
});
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
    let mut cursor = correlation::CorrelationCursor::new(left, right, ${number(input.sampleRate)}, ${number(input.onsetSeconds)}).unwrap();
    assert!(cursor.advance_admitted(0).is_err());
    let mut admitted = 0;
    let mut previous = 0;
    let mut turn = 0;
    loop {
        let quote = cursor.next_allocation_bytes();
        assert_eq!(cursor.allocate_next(quote.saturating_sub(1)), 0);
        admitted += cursor.allocate_next(quote);
        let budget = [1, 23, 997, 4096][turn % 4];
        let complete = cursor.advance_admitted(budget).unwrap();
        let (current, total) = cursor.progress();
        assert!(current - previous <= budget.min(correlation::MAX_CORRELATION_WORK_PER_ADVANCE));
        assert!(current <= total);
        previous = current;
        if complete {
            assert_eq!(current, total);
            break;
        }
        assert!(cursor.result().is_none());
        turn += 1;
    }
    let result = cursor.result().unwrap();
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
    let wire = correlation_result::encode(cursor.result().unwrap()).unwrap();
    assert_eq!(correlation_result::decode(&wire).unwrap().bands, result.bands);
    let mut invalid = wire;
    invalid[32] |= 0x80;
    assert!(correlation_result::decode(&invalid).is_err());
    let mut invalid = wire;
    invalid[8..16].copy_from_slice(&f64::NAN.to_le_bytes());
    assert!(correlation_result::decode(&invalid).is_err());
    cursor.begin_retirement();
    assert!(cursor.advance_admitted(1).is_err());
    let mut released = 0;
    while cursor.next_release_bytes() > 0 { released += cursor.release_next(cursor.next_release_bytes()); }
    assert_eq!(admitted, released);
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
extern crate self as semio_acoustic_simulation;
#[path=${JSON.stringify(resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🪞️specular/📦️packages/🦀️rust/src/csv_number.rs"))}] mod csv_number;
#[path=${JSON.stringify(resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🪞️specular/📦️packages/🦀️rust/src/correlation_result.rs"))}] mod correlation_result;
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
#[test]
fn shared_correlation_csv() {
    let result = correlation::BinauralCorrelation {
        sample_rate: ${number(exportFixture.result.sampleRate)},
        onset_seconds: ${number(exportFixture.result.onsetSeconds)},
        duration_seconds: ${number(exportFixture.result.durationSeconds)},
        bands: vec![${outputBands.join(",")}],
    };
    assert_eq!(correlation_result::csv(result.view()).unwrap(), ${JSON.stringify(exportFixture.csv)});
}
${cases}`);
  const compile = Bun.spawn(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","--test",source,"-o",runner],{stdout:"inherit",stderr:"inherit"});
  if (await compile.exited !== 0) throw new Error("Native IACC fixture compile failed");
  process.exitCode = await Bun.spawn([runner],{stdout:"inherit",stderr:"inherit"}).exited;
} finally {
  await rm(folder,{recursive:true,force:true});
}
