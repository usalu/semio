import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import opentype from 'opentype.js';

const ticket = new URL('./', import.meta.url);
const root = new URL('../../../../../../../', ticket);
const output = new URL('🗑️generated/native-pdf-profiles/', ticket);
const tender = new URL('✏️s/🔌️plugins/📑️tender/', root);
const fixture = JSON.parse(await readFile(new URL('🧪️tests/position-vat.json', tender), 'utf8'));
const priced = structuredClone(fixture.document);
priced.items[1].description = 'Stein – façade Zürich ². '.repeat(180);
const invitation = structuredClone(priced);
invitation.unpriced = true;
invitation.tax = 0;
for (const item of invitation.items) { item.price = 0; delete item.tax; }
const font = opentype.parse(Uint8Array.from(await readFile(new URL('🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf', root))).buffer);
const glyphs = Array.from({length: 0x250 - 32}, (_, i) => String.fromCodePoint(i + 32)).concat([...'–—‘’“”•…€']);
const metrics = Object.fromEntries(glyphs.filter(ch => font.charToGlyphIndex(ch) !== 0).map(ch => [ch, font.getAdvanceWidth(ch, 12, {kerning:false, features:{}})]));
await mkdir(output, {recursive:true});
await writeFile(new URL('Cargo.toml', output), `[package]\nname="tender-pdf-profile-proof"\nversion="0.1.0"\nedition="2021"\n[workspace]\n[dependencies]\nsemio-tendering={path=${JSON.stringify(fileURLToPath(new URL('🗿️artifacts/tendering/📦️packages/🦀️rust/', tender)))}}\nserde_json="1"\n`);
await mkdir(new URL('src/', output), {recursive:true});
await writeFile(new URL('src/main.rs', output), `use semio_tendering::{flow_tender, Tender};
use serde_json::{json, Value};
fn main() {
 let args: Vec<_> = std::env::args_os().collect();
 let input: Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
 let metrics: Value = serde_json::from_slice(&std::fs::read(&args[2]).unwrap()).unwrap();
 let result: Vec<_> = input.as_array().unwrap().iter().map(|value| {
  let tender = Tender::decode(value.to_string().as_bytes()).unwrap();
  [false,true].into_iter().map(|de| flow_tender(&tender, de, 32, |ch| metrics[ch.to_string()].as_f64(), || Ok(())).unwrap().into_iter().map(|p| p.lines.into_iter().map(|l| json!({"id":l.id,"text":l.text,"width":l.width,"x":l.x,"y":l.y})).collect::<Vec<_>>()).collect::<Vec<_>>()).collect::<Vec<_>>()
 }).collect();
 std::fs::write(&args[3],serde_json::to_vec(&result).unwrap()).unwrap();
}\n`);
const paths = ['documents.json', 'metrics.json', 'pages.json'].map(name => fileURLToPath(new URL(name, output)));
await writeFile(paths[0], JSON.stringify([priced, invitation]));
await writeFile(paths[1], JSON.stringify(metrics));
const result = spawnSync('sh', [fileURLToPath(new URL('native-types-cargo.sh', ticket)), 'run', '--offline', '-j1', '--manifest-path', fileURLToPath(new URL('Cargo.toml', output)), '--', ...paths], {
 cwd: fileURLToPath(root), encoding:'utf8', env:{...process.env, NATIVE_TYPES_TARGET:fileURLToPath(new URL('🗑️generated/native-types/tendering', ticket)), CARGO_PROFILE_DEV_DEBUG:'0', CARGO_INCREMENTAL:'0'}
});
assert.equal(result.status, 0, result.stderr);
const all = JSON.parse(await readFile(paths[2], 'utf8'));
const rowText = (lines, id) => lines.filter(line => line.id === id).map(line => line.text).join('');
for (const [profileIndex, locales] of all.entries()) for (const [localeIndex, pages] of locales.entries()) {
 assert.ok(pages.length > 1);
 const lines = pages.flat();
 for (const line of lines) {
  assert.ok(font.getAdvanceWidth(line.text, 12, {kerning:false, features:{}}) <= line.width + 1e-7, line.text);
  assert.ok(line.x >= 36 && line.x + line.width <= 559 && line.y >= 36 && line.y <= 776);
 }
 assert.equal(rowText(lines, 'tender-title'), priced.title);
 assert.equal(rowText(lines, 'tender-client'), priced.client);
 assert.equal(rowText(lines, 'row-1-code'), priced.items[1].code);
 assert.equal(rowText(lines, 'row-1-description'), priced.items[1].description);
 assert.equal(rowText(lines, 'row-1-unit'), priced.items[1].unit);
 if (profileIndex === 1) {
  assert.equal(rowText(lines, 'tender-invitation'), localeIndex ? 'AUSSCHREIBUNG' : 'INVITATION TO BID');
  assert.ok(lines.every(line => !/^(?:total-|tax-label|net-label|gross-label|uncounted-label|row-\d+-(?:price|price-label|currency|amount))/.test(line.id)));
 } else {
  assert.equal(rowText(lines, 'total-net'), localeIndex ? '27,13' : '27.13');
  assert.equal(rowText(lines, 'total-gross'), localeIndex ? 'EUR 28,94' : 'EUR 28.94');
  const taxLabels = lines.filter(line => /^tax-label/.test(line.id));
  for (const [rate,, cents] of fixture.allocations) {
   const label = taxLabels.find(line => line.text.includes(`${rate}%`));
   assert.ok(label, `${rate}% VAT`);
   const suffix = label.id.slice('tax-label'.length);
   const expected = (cents / 100).toFixed(2).replace('.', localeIndex ? ',' : '.');
   assert.equal(rowText(lines, `total-tax${suffix}`), expected);
  }
 }
}
console.log('Native PDF flow matched mixed VAT and unpriced invitation fixture in English and German; OpenType.js verified all page widths.');
