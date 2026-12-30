const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {spawnSync} = require('node:child_process');

const production = fs.readFileSync(path.join(process.argv[2], '🖼️page-picture', '🦀️.rs'), 'utf8');
const limit = production.match(/^const LAYER_LIMIT: usize = [\d_]+;/m)?.[0];
const implementation = production.match(/^pub fn page_picture[\s\S]+?^\}/m)?.[0];
assert.ok(limit && implementation, 'extract actual thumbnail renderer entry point');
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, 'thumbnail-layer-limit.json'), 'utf8'));
const checks = cases.map(test => {
  const calls = test.picture ? test.count : 0;
  const expected = test.picture ? 'Some(if count == 0 { "white" } else { "red" }.to_owned())' : 'None';
  return `let count: usize = ${test.count}; let bypass = [vec![], vec![Value(false); count.saturating_sub(1)], vec![Value(true); usize::from(count > 0)], vec![]]; DRAWS.store(0, Relaxed); ALLOC.store(0, Relaxed); assert_eq!(page_picture(bypass.iter().flatten(), [0.0, 0.0, 4.0, 4.0], 4.0), ${expected}, "${test.id}"); assert_eq!(DRAWS.load(Relaxed), ${calls}); assert_eq!(ALLOC.load(Relaxed), ${Number(test.picture)});`;
});
const source = [limit,`
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static DRAWS: AtomicUsize = AtomicUsize::new(0);
static ALLOC: AtomicUsize = AtomicUsize::new(0);
#[derive(Clone)]
pub struct Value(bool);
const BORDER: () = ();
const COLOR_STEP: f64 = 1.0;
struct PageRaster(bool);
impl PageRaster {
    fn dimensions(_: [f64; 4], _: f64) -> Option<()> { Some(()) }
    fn new(_: (), _: Option<()>, _: bool) -> Option<Self> { ALLOC.fetch_add(1, Relaxed); Some(Self(false)) }
    fn draw(&mut self, value: &Value) -> Result<(), ()> { DRAWS.fetch_add(1, Relaxed); self.0 = value.0; Ok(()) }
    fn finish(self, _: f64) -> Option<bool> { Some(self.0) }
}
fn png_data_url(&red: &bool) -> Option<String> { Some(if red { "red" } else { "white" }.to_owned()) }
`,implementation,'fn main() {',...checks,'}'].join('\n');
const generated = path.join(__dirname, '🗑️generated');
const rs = path.join(generated, 'thumbnail-layer-limit.rs');
const executable = path.join(generated, process.platform === 'win32' ? 'thumbnail-layer-limit.exe' : 'thumbnail-layer-limit');
fs.writeFileSync(rs, source);
const rustc = spawnSync('rustup', ['run', 'nightly-2026-07-20', 'rustc', '--edition=2021', '--crate-name', 'thumbnail_layer_limit', rs, '-o', executable], {stdio: 'inherit'});
assert.equal(rustc.status, 0, 'Rust compile');
assert.equal(spawnSync(executable, [], {stdio: 'inherit'}).status, 0, 'thumbnail cap cases');
console.log(`${cases.length} exact user thumbnail layer-limit cases passed`);
