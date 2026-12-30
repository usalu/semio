from pathlib import Path
import json
import re
import subprocess
import tempfile

root = Path.cwd()
scene = next(root.glob('✏️s/*/🪺️nest/*/◻️2d/*/*/*/*/🖼️scene'))
ticket = Path(__file__).parent
fixture = json.loads((scene / '🧪️tests/🧫️fixtures/🔣️.json').read_text())['projection']
stock = ','.join(
    f'Stock {{ id: "{row["id"]}".into(), quantity: {row["quantity"]}, holes: Vec::new(), width: {float(row["width"])}, height: {float(row["height"])} }}'
    for row in fixture['stock']
)
keys = ','.join(
    f'({next(index for index, stock in enumerate(fixture["stock"]) if stock["id"] == row["stockId"])}, {row["copy"]})'
    for row in fixture['sheets']
)
source = (scene / '🦀️.rs').read_text()
def declaration(name):
    return re.search(r'^(?:pub )?' + name + r'\b.*?^\}', source, re.M | re.S).group(0)

units = '\n'.join([
    '#[derive(Clone, Debug, PartialEq)]', declaration('struct Sheet'), declaration('impl Sheet'),
    declaration('fn bounds'), declaration('fn layout_sheets'), declaration('fn sheet_at'), declaration('fn sheet_hit'), declaration('fn contains'),
    '#[derive(Clone, Copy, Debug, PartialEq)]', declaration('struct Fit'), declaration('impl Fit'),
    declaration('fn fit_sheets'), declaration('struct Projection'), declaration('fn restore_projection'),
])
program = f'''
use std::collections::{{BTreeSet, BTreeMap}};
const SHEET_GAP: f64 = 0.06;
const CANVAS_EXTENT: f64 = {float(fixture['canvasExtent'])};
struct Stock {{ id: String, quantity: u32, holes: Vec<[[f64; 2]; 4]>, width: f64, height: f64 }}
pub struct Nest2dSnapshot {{ stock: Vec<Stock> }}
fn stock_ring(row: &Stock) -> [[f64; 2]; 4] {{ [[0.0, 0.0], [row.width, 0.0], [row.width, row.height], [0.0, row.height]] }}
fn ring(outline: &[[f64; 2]; 4]) -> [[f64; 2]; 4] {{ *outline }}

{units}

fn main() {{
    let mut doc = Nest2dSnapshot {{ stock: vec![{stock}] }};
    let sheets = layout_sheets(&doc, [{keys}]);
    let offsets: Vec<_> = sheets.iter().flat_map(|sheet| sheet.offset).collect();
    let ids: Vec<_> = sheets.iter().map(|sheet| doc.stock[sheet.stock].id.clone()).collect();
    let copies: Vec<_> = sheets.iter().map(|sheet| sheet.copy).collect();
    let fit = fit_sheets(&sheets);
    let params = [fit.scale, fit.offset[0], fit.offset[1]];
    let canvas = fit.canvas({list(map(float,fixture['dropWorld']))!r});
    doc.stock[1].width = {float(fixture['peerWidth'])};
    assert_ne!(layout_sheets(&doc, [{keys}])[2].offset, sheets[2].offset);
    let frozen = restore_projection(&doc, &ids, &copies, &params, &offsets).unwrap();
    let point = frozen.fit.layout(canvas);
    let drop = sheet_at(&frozen.sheets, point).unwrap();
    assert_eq!(sheet_hit(&doc, &frozen.sheets, point), Some(drop));
    let expected = {list(map(float,fixture['dropLocal']))!r};
    assert_eq!(drop.copy, {fixture['preview'][0]['stockCopy']});
    assert!((point[0] - drop.offset[0] - expected[0]).abs() < 1e-9);
    assert!((point[1] - drop.offset[1] - expected[1]).abs() < 1e-9);
    assert_eq!(frozen.sheets[1].local[2], {float(fixture['peerWidth'])});
    assert_eq!(drop.offset, sheets[2].offset);
    doc.stock.remove(1);
    let remaining = restore_projection(&doc, &ids, &copies, &params, &offsets).unwrap();
    assert_eq!(remaining.sheets.len(), 2);
    assert_eq!(remaining.sheets[1], *drop);
    doc.stock[0].quantity = 1;
    let remaining = restore_projection(&doc, &ids, &copies, &params, &offsets).unwrap();
    assert_eq!(remaining.sheets.len(), 1);
    assert!(restore_projection(&doc, &ids, &copies, &params, &offsets[..4]).is_none());
    assert!(restore_projection(&doc, &ids, &[0; 3], &params, &offsets).is_none());
    assert!(restore_projection(&doc, &ids, &copies, &[f64::NAN, 0.0, 0.0], &offsets).is_none());
}}
'''

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = Path(scratch)
    (path / 'main.rs').write_text(program)
    executable = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(path / 'main.rs'), '-o', str(executable)], check=True)
    subprocess.run([executable], check=True)
print('Passed scene geometry, copied stock, resize, deletion, quantity, and malformed captures.')
