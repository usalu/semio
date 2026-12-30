const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {spawnSync} = require('node:child_process');

const scene = fs.readFileSync(path.join(process.argv[2], '🗺️scene', '🦀️.rs'), 'utf8');
const picture = scene.match(/^pub fn page_pictures[\s\S]+?^\}/m)?.[0];
assert.ok(picture);
const source = [`
use std::cell::OnceCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static CLONES: AtomicUsize = AtomicUsize::new(0);
const THUMBNAIL_EDGE: f64 = 96.0;
type Value = u32;
#[derive(Clone, Copy)]
struct PageViewport(u32);
impl PageViewport { fn clip_rect(self) -> [f64;4] { [f64::from(self.0),0.0,1.0,1.0] } }
pub struct PageSheet(Vec<PageViewport>);
impl PageSheet {
    fn viewports(&self) -> Viewports<'_> { Viewports(&self.0) }
    fn viewport(&self, index: usize) -> Option<PageViewport> { self.0.get(index).copied() }
}
struct Viewports<'a>(&'a [PageViewport]);
impl Viewports<'_> {
    fn to_vec(self) -> Vec<PageViewport> { CLONES.fetch_add(self.0.len(), Relaxed); self.0.to_vec() }
}
pub struct PdfSnapshot { pages: Vec<u32> }
struct FontMeasurements;
impl FontMeasurements { fn new(_: &PdfSnapshot) -> Self { Self } }
struct Layers;
impl Layers { fn new(_: &PdfSnapshot, _: &str) -> Self { Self } }
struct FormPaint;
impl FormPaint { fn new(_: FontMeasurements, _: Layers) -> Self { Self } }
struct Object { layers: Vec<Value> }
struct Painted { objects: Vec<Object>, picture: OnceCell<Option<Rc<str>>> }
fn sync_paint_cache(_: &PdfSnapshot, _: &str) {}
fn page_paint(_: &PdfSnapshot, index: usize, page: &u32, viewport: PageViewport, _: &mut FormPaint) -> Painted {
    assert_eq!((*page, viewport.0), (index as u32, index as u32));
    Painted { objects: vec![Object { layers: vec![*page] }], picture: OnceCell::new() }
}
fn page_picture<'a>(mut layers: impl Iterator<Item = &'a Value>, frame: [f64;4], _: f64) -> Option<String> {
    let value = *layers.next()?;
    assert_eq!(frame[0], f64::from(value));
    Some(value.to_string())
}
`, picture, `
fn leaf(data: &mut dyn FnMut(usize) -> Option<Rc<str>>) {
    assert_eq!(data(51_127).as_deref(), Some("51127"));
    assert_eq!(data(51_128).as_deref(), None);
}
fn main() {
    let snapshot = PdfSnapshot { pages: (0..51_128).collect() };
    let sheet = PageSheet((0..51_128).map(PageViewport).collect());
    leaf(&mut page_pictures(&snapshot, &sheet, ""));
    assert_eq!(CLONES.load(Relaxed), 0);
    leaf(&mut page_pictures(&snapshot, &PageSheet((0..51_128).map(PageViewport).collect()), ""));
    assert_eq!(CLONES.load(Relaxed), 0);
}`].join('\n');
const generated = path.join(__dirname, '🗑️generated');
const rs = path.join(generated, 'thumbnail-viewport-borrow.rs');
const executable = path.join(generated, process.platform === 'win32' ? 'thumbnail-viewport-borrow.exe' : 'thumbnail-viewport-borrow');
fs.writeFileSync(rs, source);
const rustc = spawnSync('rustup', ['run', 'nightly-2026-07-20', 'rustc', '--edition=2021', '-A', 'dead_code', '--crate-name', 'thumbnail_viewport_borrow', rs, '-o', executable], {stdio: 'inherit'});
assert.equal(rustc.status, 0, 'Rust compile');
assert.equal(spawnSync(executable, [], {stdio: 'inherit'}).status, 0, 'thumbnail coordinate reading');
console.log('thumbnail viewport access reused sheet for persistent and temporary callers and addressed the real window');
