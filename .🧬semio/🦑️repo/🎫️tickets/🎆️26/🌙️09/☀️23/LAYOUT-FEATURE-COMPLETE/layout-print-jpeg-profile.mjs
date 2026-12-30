/** 📦️ Checks exact ICC chunk assembly against a JPEG and profile produced by Sharp. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const fixture = JSON.parse(readFileSync(new URL("./layout-print-jpeg-profile.json", import.meta.url), "utf8"));
const owner = "🧰️framework/🔨️modules/🔲️pixels/🌈️colour";
const source = readFileSync(owner + "/📦️containers/🦀️.rs", "utf8");
const policy = readFileSync(owner + "/🦀️.rs", "utf8").match(/pub const MAXIMUM_PROFILE_BYTES: usize = ([^;]+);/u)?.[1];
const block = source.slice(source.indexOf("fn jpeg("), source.indexOf("fn tiff("));
assert.ok(policy && block.startsWith("fn jpeg("));
const image = () => sharp({ create: { width: 3, height: 2, channels: 3, background: "#995533" } });
const withProfile = await image().withIccProfile("p3").jpeg().toBuffer();
const expected = (await sharp(withProfile).metadata()).icc;
assert.ok(expected?.length > 32);
const bare = await image().jpeg().toBuffer();
assert.equal((await sharp(bare).metadata()).icc, undefined);
const part = (at, count, bytes) => {
  const block = Buffer.alloc(18);
  block.set([255, 226]);
  block.writeUInt16BE(bytes.length + 16, 2);
  block.write("ICC_PROFILE\0", 4, "binary");
  block[16] = at;
  block[17] = count;
  return Buffer.concat([block, bytes]);
};
const pieces = [expected.subarray(0, 27), expected.subarray(27)];
const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(root, { recursive: true });
const staging = mkdtempSync(join(root, "profile-"));
try {
  const rust = join(staging, "icc.rs");
  const bin = join(staging, process.platform === "win32" ? "icc.exe" : "icc");
  writeFileSync(rust, `
#[derive(Debug)] enum ColourRefusal { Damaged }
struct Embedded { profile: Vec<u8>, grey: bool }
const MAXIMUM_PROFILE_BYTES: usize = ${policy};
${block}
fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    match jpeg(&std::fs::read(path).unwrap()) {
        Ok(Some(embedded)) => {
            assert!(!embedded.grey);
            std::io::Write::write_all(&mut std::io::stdout(), &embedded.profile).unwrap();
        }
        Ok(None) => std::process::exit(2),
        Err(_) => std::process::exit(3),
    }
}
`);
  execFileSync("rustc", ["--edition=2021", rust, "-o", bin], { stdio: "inherit" });
  for (const [at, row] of fixture.cases.entries()) {
    const maximumPart = 65_519;
    const count = Math.floor(fixture.maximumBytes / maximumPart) + 1;
    const blocks = row.oversized ? Array.from({ length: count }, (_, index) =>
      part(index + 1, count, Buffer.alloc(maximumPart, 1))) : row.parts.map(index => part(index, row.count, pieces[index - 1] ?? pieces[0]));
    const paths = join(staging, at + ".jpg");
    const bytes = Buffer.concat([bare.subarray(0, 2), ...blocks, bare.subarray(2)]);
    writeFileSync(paths, bytes);
    if (!row.accepted) {
      assert.throws(() => execFileSync(bin, [paths]), error => error.status === 3, row.id);
      continue;
    }
    assert.deepEqual((await sharp(bytes).metadata()).icc, expected);
    assert.deepEqual(execFileSync(bin, [paths]), expected);
  }
  console.log(`${fixture.cases.length} ICC assembly cases passed, including an independently verified Display P3 profile`);
} finally {
  rmSync(staging, { recursive: true, force: true });
}
