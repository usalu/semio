import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import opentype from 'opentype.js';

const ticket = new URL('./', import.meta.url);
const root = new URL('../../../../../../../', ticket);
const generated = new URL('🗑️generated/pdf-font-proof/', ticket);
const fontPath = fileURLToPath(new URL('🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf', root));
const parserPath = fileURLToPath(new URL('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔤️fonts/🔠️truetype/🦀️.rs', root));
const source = fileURLToPath(new URL('proof.rs', generated));
const binary = fileURLToPath(new URL(process.platform === 'win32' ? 'proof.exe' : 'proof', generated));
await mkdir(generated, {recursive: true});
await writeFile(source, `#[path = ${JSON.stringify(parserPath)}] mod truetype;
fn main() {
    let font = truetype::TrueTypeFont::parse(&std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap()).unwrap();
    let mut codes: Vec<u32> = (32..=0x024f).collect();
    codes.extend(['–', '—', '‘', '’', '“', '”', '•', '…', '€'].map(|c| c as u32));
    for code in codes {
        let c = char::from_u32(code).unwrap();
        if c.is_control() { continue; }
        if let Some(gid) = font.glyph_for_char(c) { println!("{code} {gid} {:.10}", font.advance_1000(gid) * 0.012); }
        else { println!("{code} -1 0"); }
    }
}
`);
const compile = spawnSync('rustc', ['--edition=2021', '-A', 'dead_code', source, '-o', binary], {encoding: 'utf8'});
assert.equal(compile.status, 0, compile.stderr);
const run = spawnSync(binary, [fontPath], {encoding: 'utf8'});
assert.equal(run.status, 0, run.stderr);
const font = opentype.parse(Uint8Array.from(await readFile(fontPath)).buffer);
const glyphs = new Map();
let supported = 0;
for (const line of run.stdout.trim().split('\n')) {
  const [code, actualGid, actualWidth] = line.split(' ').map(Number);
  const scalar = String.fromCodePoint(code);
  const expectedGid = font.charToGlyphIndex(scalar);
  assert.notEqual(actualGid, 0, `notdef glyph U+${code.toString(16)}`);
  assert.equal(actualGid < 0 ? 0 : actualGid, expectedGid, `glyph U+${code.toString(16)}`);
  if (!expectedGid) continue;
  supported++;
  const expectedWidth = font.getAdvanceWidth(scalar, 12, {kerning: false, features: {}});
  assert.ok(Math.abs(actualWidth - expectedWidth) < 1e-7, `width U+${code.toString(16)}`);
  assert.ok(!glyphs.has(actualGid), `shared glyph for U+${code.toString(16)} and U+${glyphs.get(actualGid)?.toString(16)}`);
  glyphs.set(actualGid, code);
}
assert.ok(supported > 200);
console.log(`Production TrueType parser matched OpenType.js for ${supported} supported PDF scalars; no allowed scalars share a glyph.`);
