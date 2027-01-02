import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { csvFormatRows, csvParseRows } from "d3-dsv";

const engine = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/src/lib.rs");
const app = resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const { scene } = await Bun.file(join(app, "native-pair-metrics.fixture.json")).json();
const fixture = csvParseRows(await Bun.file(join(app, "analysis-report.fixture.csv")).text());
const transitionCases = await Bun.file(join(app, "schroeder-frequency.fixture.json")).json();
scene.sources[0].id = '=source,"quoted"';
scene.receivers[0].id = "-listener";
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "analysis-report-"));
const f64 = value => String(value) + "_f64";
const optional = value => value === null ? "None" : "Some(" + f64(value) + ")";
const point = p => "Position { " + Object.entries(p).map(([axis, n]) => axis + ": " + f64(n)).join(", ") + " }";
const source = value => [
  "Source { id: " + JSON.stringify(value.id) + ".into()",
  "position: " + point(value.position),
  "power: " + f64(value.power),
  "heading: " + f64(value.heading),
  "directivity: Directivity::" + (value.directivity === "omni" ? "Omni" : "Cardioid") + " }"
].join(", ");
const listener = value => [
  "Receiver { id: " + JSON.stringify(value.id) + ".into()",
  "position: " + point(value.position),
  "heading: " + f64(value.heading) + " }"
].join(", ");
const room = scene.room;
const boundaryOrder = ["left", "right", "front", "back", "floor", "ceiling"];

try {
  const roomSource = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🚪️room/📊️room-analysis-export.rs");
  const ast = Bun.spawn(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Zunpretty=ast-tree", roomSource], { stdout: "ignore", stderr: "inherit" });
  assert.equal(await ast.exited, 0, "room source parses as Rust");
  const target = join(folder, "report.rs");
  const runner = join(folder, process.platform === "win32" ? "report.exe" : "report");
  await writeFile(target, `#[path=${JSON.stringify(engine)}] mod acoustic;
pub use acoustic::*;
use std::io::Write;
fn cursor_check(grant: usize) {
    use analysis_report::{CsvCursor, NumericRow};
    let mut cursor = CsvCursor::default();
    let mut loads = 0;
    let mut output = std::io::stdout().lock();
    loop {
        let mut load = |pair: usize| -> Result<Option<[NumericRow; 7]>, ()> {
            if pair == 64 { return Ok(None); }
            assert_eq!(pair, loads);
            loads += 1;
            let mut rows = [NumericRow::default(); 7];
            for (index, row) in rows.iter_mut().enumerate() { row.values[0] = (pair * 7 + index) as f64; }
            Ok(Some(rows))
        };
        let mut encode = |row: usize, values: &[NumericRow; 7]| -> Result<String, ()> {
            if row == 0 { return Ok("id,value\\r\\n".into()); }
            let pair = (row - 1) / 7;
            let id = format!("{}={},\\\"\\n{}", pair / 8, pair % 8, "😀".repeat(127));
            Ok(format!("\\\"{}\\\",{}\\r\\n", id.replace('\\\"', "\\\"\\\""), values[(row - 1) % 7].values[0]))
        };
        assert_eq!(cursor.advance(0, &mut load, &mut encode), Ok(Some(vec![])));
        let Some(chunk) = cursor.advance(grant, &mut load, &mut encode).unwrap() else { break };
        assert!(!chunk.is_empty() && chunk.len() <= grant);
        output.write_all(&chunk).unwrap();
    }
    assert_eq!(loads, 64);
    assert_eq!(cursor.row(), 449);
    assert!(std::mem::size_of::<CsvCursor>() <= 1300);
}
fn main() {
    if let Some(grant) = std::env::args().nth(1) { cursor_check(grant.parse().unwrap()); return; }
    for (volume, at500, at1000, expected) in [${transitionCases.map(row => "(" + [f64(row.volume), optional(row.rt60At500Hz), optional(row.rt60At1000Hz), optional(row.expectedHz)].join(", ") + ")").join(", ")}] {
        match (schroeder_frequency(volume, at500, at1000), expected) {
            (Some(actual), Some(expected)) => assert!((actual - expected).abs() < 1e-10),
            (None, None) => (),
            values => panic!("unexpected transition result: {values:?}"),
        }
    }
    let room = Room {
        width: ${f64(room.width)}, depth: ${f64(room.depth)}, height: ${f64(room.height)},
        temperature: ${f64(room.temperature)}, relative_humidity: ${f64(room.relativeHumidity)},
        air_absorption: ${room.airAbsorption},
        boundaries: [${boundaryOrder.map(name => "[" + room.boundaries[name].map(f64).join(",") + "]").join(",")}],
    };
    let scene = Scene {
        room, sources: vec![${scene.sources.map(source).join(",")}],
        receivers: vec![${scene.receivers.map(listener).join(",")}],
    };
    let acoustic = room_acoustics(&scene.room).unwrap();
    let result = simulate(&scene).unwrap();
    let mut output = std::io::stdout().lock();
    let mut row = |cells: &[&str]| for cell in cells {
        output.write_all(cell.as_bytes()).unwrap();
        output.write_all(&[0]).unwrap();
    };
    row(&analysis_report::COLUMNS);
    for pair in &result.pairs {
        for reflection in &pair.reflections {
            for (point, side) in reflection.points.iter().zip(&reflection.boundaries) {
                let (actual, plane) = match *side {
                    "left" => (point.x, 0.0), "right" => (point.x, scene.room.width),
                    "front" => (point.y, 0.0), "back" => (point.y, scene.room.depth),
                    "floor" => (point.z, 0.0), "ceiling" => (point.z, scene.room.height),
                    _ => panic!("unknown boundary: {side}"),
                };
                assert_eq!(actual, plane, "reflection wall {side}");
            }
        }
    }
    for ((source, listener), all) in scene.sources.iter().flat_map(|source| scene.receivers.iter().map(move |listener| (source,listener))).zip(&result.pairs) {
        let single = simulate(&Scene { room: scene.room.clone(), sources: vec![source.clone()], receivers: vec![listener.clone()] }).unwrap();
        let rows = analysis_report::pair_rows(&acoustic, &single.pairs[0]);
        assert_eq!(rows, analysis_report::pair_rows(&acoustic, all));
        for cells in &rows { row(&cells.each_ref().map(String::as_str)); }
    }
    let started = std::time::Instant::now();
    for source_index in 0..MAX_POINTS {
        let mut source = scene.sources[0].clone();
        source.id = format!("{source_index}{}", "😀".repeat(127));
        source.position.y += source_index as f64 * 0.05;
        for listener_index in 0..MAX_POINTS {
            let mut receiver = scene.receivers[0].clone();
            receiver.id = format!("{listener_index}{}", "😀".repeat(127));
            receiver.position.y += listener_index as f64 * 0.05;
            let single = simulate(&Scene { room: scene.room.clone(), sources: vec![source.clone()], receivers: vec![receiver] }).unwrap();
            std::hint::black_box(analysis_report::pair_rows(&acoustic, &single.pairs[0]));
        }
    }
    eprintln!("Projected 64 pairs with maximum-length IDs in {} microseconds.", started.elapsed().as_micros());
}`);
  const compile = Bun.spawn(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-O", target, "-o", runner], { stdout: "inherit", stderr: "inherit" });
  assert.equal(await compile.exited, 0);
  const cursorRows = [["id", "value"]];
  for (let pair = 0; pair < 64; pair++) for (let row = 0; row < 7; row++) {
    cursorRows.push([`${Math.floor(pair / 8)}=${pair % 8},"\n${"😀".repeat(127)}`, String(pair * 7 + row)]);
  }
  const cursorExpected = cursorRows.map(row => csvFormatRows([row]) + "\r\n").join("");
  for (const grant of [1, 37, 256, 4096]) {
    const cursor = Bun.spawn([runner, String(grant)], { stdout: "pipe", stderr: "inherit" });
    const bytes = await new Response(cursor.stdout).text();
    assert.equal(await cursor.exited, 0);
    assert.equal(bytes, cursorExpected, `cursor bytes with ${grant}-byte grants`);
    assert.deepEqual(csvParseRows(bytes), cursorRows);
  }
  console.log("The production cursor matches d3 CSV bytes for 64 pairs and four grant sizes.");
  const exec = Bun.spawn([runner], { stdout: "pipe", stderr: "inherit" });
  const emitted = (await new Response(exec.stdout).text()).split("\0");
  assert.equal(await exec.exited, 0);
  assert.equal(emitted.pop(), "");
  const rows = [];
  const columns = fixture[0].length;
  for (let i = 0; i < emitted.length; i += columns) rows.push(emitted.slice(i, i + columns));
  const actual = csvParseRows(csvFormatRows(rows));
  const expected = fixture;
  assert.equal(actual.length, 29);
  assert.equal(actual.length, expected.length);
  assert.deepEqual(actual[0], expected[0]);
  for (let i = 1; i < actual.length; i++) {
    for (let column = 0; column < columns; column++) {
      const [a, b] = [actual[i][column], expected[i][column]];
      if (column < 3 || a === "" || b === "") assert.equal(a, b, `row ${i} column ${column}`);
      else assert.ok(Math.abs(Number(a) - Number(b)) <= 1e-8 * Math.max(Math.abs(Number(b)), 1), `row ${i} column ${column}: ${a} vs ${b}`);
    }
  }
  console.log("The Rust report rows match the browser-generated CSV in all 28 pair rows.");
} finally {
  await rm(folder, { recursive: true, force: true });
}
