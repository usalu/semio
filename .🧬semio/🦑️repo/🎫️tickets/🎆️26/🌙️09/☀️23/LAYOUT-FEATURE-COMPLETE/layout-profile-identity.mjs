/** 🎚️ Compares a narrow cross-channel ICC error with a linear sRGB conversion from CSS Color. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { convert } from "@asamuzakjp/css-color";

const owner = "🧰️framework/🔨️modules/🔲️pixels/🌈️colour";
const profile = resolve(owner, "📐️profile/🦀️.rs");
const fixtures = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/profile-identity.json"), "utf8"));
const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(root, { recursive: true });
const staging = mkdtempSync(join(root, "profile-identity-"));
try {
  const rust = join(staging, "identity.rs");
  const bin = join(staging, process.platform === "win32" ? "identity.exe" : "identity");
  writeFileSync(rust, `
  #[allow(dead_code)] #[derive(Debug)] enum ColourRefusal { Damaged, Unsupported }
  mod exact {
    include!(${JSON.stringify(join(staging,"profile.rs"))});
    pub fn convert(profile: &[u8], grey: bool, input: &mut [u8]) -> bool {
      let Some(transform) = ColourTransform::new(profile, grey).unwrap() else { return false; };
      transform.apply(input);
      true
    }
    pub fn classify(gain: f64, red_at_two: f64, mut pixel: [u8; 4]) -> (bool, [u8; 4]) {
      let mut linear = [std::array::from_fn(|value| decode_srgb(value as f64 / 255.0)); 3];
      linear[0][2] = decode_srgb(red_at_two / 255.0);
      let transform = ColourTransform {
        linear, matrix: [[1.0, gain, -gain], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        thresholds: std::array::from_fn(|value| decode_srgb((value as f64 + 0.5) / 255.0)), grey: false,
      };
      transform.apply(&mut pixel);
      (transform.is_identity(), pixel)
    }
  }
  fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    if a[0] == "--icc" {
      let mut input = std::fs::read(&a[2]).unwrap();
      if !exact::convert(&std::fs::read(&a[1]).unwrap(), a[3] == "true", &mut input) { return; }
      std::io::Write::write_all(&mut std::io::stdout(), &input).unwrap();
      return;
    }
    let pixel = std::array::from_fn(|i| a[i + 2].parse().unwrap());
    let (unchanged, pixel) = exact::classify(a[0].parse().unwrap(), a[1].parse().unwrap(), pixel);
    println!("{unchanged},{}", pixel.iter().map(ToString::to_string).collect::<Vec<_>>().join(","));
  }
  `);
  writeFileSync(join(staging, "profile.rs"), readFileSync(profile, "utf8").replace(/^\/\/!.*\n/gmu, ""));
  execFileSync("rustc", ["--edition=2021", "-A", "dead_code", rust, "-o", bin], { stdio: "inherit" });
  for (const row of fixtures.cases) {
    const [r, g, b, a] = row.source;
    const red = (r === 2 ? row.redAtTwo : r) / 3294.6;
    const green = g / 255;
    const blue = b / 255;
    const independent = convert.colorToRgb(`color(srgb-linear ${red + row.gain * (green - blue)} ${green} ${blue})`);
    const bytes = [...independent.slice(0, 3).map(Math.round), a];
    assert.deepEqual(bytes, row.expected, row.id);
    assert.deepEqual(bytes.every((value, i) => Math.abs(value - row.source[i]) <= 1), row.unchanged, row.id);
    const actual = execFileSync(bin, [row.gain, row.redAtTwo, ...row.source].map(String), { encoding: "utf8" }).trim();
    assert.equal(actual, [row.unchanged, ...row.expected].join(","), row.id);
  }
  const containerFixtures = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
  for (const [cases, unchanged] of [[containerFixtures.converted, false], [containerFixtures.unchanged, true]]) {
    for (const row of cases) {
      const metadata = await sharp(Buffer.from(row.file, "base64")).metadata();
      if (!metadata.icc) {
        assert.ok(unchanged, row.name);
        continue;
      }
      const paths = [join(staging, "source.icc"), join(staging, "source.rgba")];
      writeFileSync(paths[0], metadata.icc);
      writeFileSync(paths[1], Buffer.from(row.decoded ?? []));
      const actual = execFileSync(bin, ["--icc", ...paths, String(metadata.icc.toString("ascii", 16, 20) === "GRAY")]);
      if (unchanged) {
        assert.equal(actual.length, 0, row.name);
      } else {
        assert.equal(actual.length, row.rgba.length, row.name);
        assert.ok(actual.every((value, i) => Math.abs(value - row.rgba[i]) <= row.tolerance), row.name);
      }
    }
  }
  console.log("8 existing ICC container witnesses matched Sharp and the neutral reference");
  console.log(`${fixtures.cases.length} ICC identity cases matched CSS Color`);
} finally {
  rmSync(staging, { recursive: true, force: true });
}
