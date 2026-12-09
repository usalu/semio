/** 🧮 Verifies the production contact calculation against D3 polygon integration without building the editor. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { polygonArea, polygonCentroid } from "d3-polygon";

const ticket = import.meta.dirname;
const source = readFileSync("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🖐️handcrafted/🦶️footing/🦀️.rs", "utf8");
const implementation = source.match(/#\[derive\(Clone, Copy, Debug, PartialEq\)\]\npub struct Contact[\s\S]+?(?=\nfn section\()/)?.[0];
assert.ok(implementation, "Production contact implementation");
const fixture = JSON.parse(readFileSync(join(ticket, "en1997-contact-cases.json"), "utf8"));
const channel = readFileSync("rust-toolchain.toml", "utf8").match(/^channel\s*=\s*"([^"]+)"/m)?.[1];
assert.ok(channel, "Pinned Rust toolchain");
const generated = join(ticket, "🗑️generated");
mkdirSync(generated, { recursive: true });
const directory = mkdtempSync(join(generated, "contact-law-"));
const temporary = join(directory, "contact.rs");
const binary = join(directory, process.platform === "win32" ? "contact.exe" : "contact");
const close = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-8, `${actual} ≠ ${expected}`);

try {
  writeFileSync(temporary, `
pub struct SpreadFoundation { width: f64, length: f64, load_cases: Vec<LoadCase> }
struct LoadCase { id: String, vertical_permanent: f64, vertical_variable: f64, moment_permanent: f64, moment_variable: f64 }
${implementation}
fn main() {
    let values: Vec<f64> = std::env::args().skip(1).map(|arg| arg.parse().unwrap()).collect();
    let footing = SpreadFoundation { width: values[0], length: values[1], load_cases: vec![LoadCase {
        id: "case".into(), vertical_permanent: values[2], vertical_variable: 0.0, moment_permanent: values[3], moment_variable: 0.0,
    }] };
    match contact(&footing) {
        None => println!("refused"),
        Some((_, c)) => println!("{} {} {} {}", c.contact_width_m, c.q_min_kpa, c.q_max_kpa, u8::from(c.moment_positive)),
    }
}
`);
  const tool = process.env.NORM_CONTACT_NATIVE === "1"
    ? ["rustc"]
    : ["repo", "tools", "exec", "--light", "rustup", "--", "run", channel, "rustc"];
  const compile = spawnSync(tool[0], [...tool.slice(1), temporary, "-o", binary], { encoding: "utf8", timeout: 60000 });
  assert.equal(compile.status, 0, compile.stderr + compile.stdout);
  const { widthMetres, lengthMetres, verticalNewtons } = fixture;
  for (const row of fixture.cases) {
    const run = spawnSync(binary, [widthMetres, lengthMetres, verticalNewtons, row.momentNewtonMetres].map(String), { encoding: "utf8" });
    assert.equal(run.status, 0, run.stderr);
    if (row.reachMetres === null) {
      assert.equal(run.stdout.trim(), "refused");
      continue;
    }
    const [reach, minimum, maximum, positive] = run.stdout.trim().split(" ").map(Number);
    close(reach, row.reachMetres);
    close(minimum, row.minimumKilopascals);
    close(maximum, row.maximumKilopascals);
    const edge = widthMetres / 2;
    const left = positive ? edge - reach : -edge;
    const right = left + reach;
    const pressure = [[left, 0], [right, 0], [right, positive ? maximum : minimum], [left, positive ? minimum : maximum]];
    const force = Math.abs(polygonArea(pressure)) * lengthMetres * 1000;
    close(force, verticalNewtons);
    close(polygonCentroid(pressure)[0] * force, row.momentNewtonMetres);
  }
  console.log(`EN 1997 contact checks passed for ${fixture.cases.length} cases`);
} finally {
  rmSync(directory, { recursive: true });
}
