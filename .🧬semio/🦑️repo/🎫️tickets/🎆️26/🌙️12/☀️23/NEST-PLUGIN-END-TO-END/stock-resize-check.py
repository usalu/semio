from pathlib import Path
import subprocess
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
source = (root / "✏️editor/🧭️dispatch/🦀️.rs").read_text()
function = source[source.index("pub(super) fn stock_resize("):source.index("pub(super) fn stock_resize_leaf(")].replace("pub(super) fn", "fn", 1)
stub = '''
#[derive(Clone, Debug)]
struct Rectangle { width: f64, height: f64 }
#[derive(Clone, Debug)]
enum Nest2dStockOutline { Rectangle(Rectangle), Other }
#[derive(Clone, Debug)]
struct Stock { id: String, outline: Nest2dStockOutline, cost: f64 }
#[derive(Clone, Debug)]
struct Nest2dSnapshot { stock: Vec<Stock> }
fn validate_stock(stock: &Stock) -> Result<(), ()> {
    match &stock.outline { Nest2dStockOutline::Rectangle(size) if size.width.is_finite() && size.height.is_finite() && size.width > 0.0 && size.height > 0.0 => Ok(()), _ => Err(()) }
}
'''
test = '''
#[test]
fn resize_preserves_fields_and_rejects_conflict_and_invalid_size() {
    let doc = Nest2dSnapshot { stock: vec![Stock { id: "sheet".into(), outline: Nest2dStockOutline::Rectangle(Rectangle { width: 100.0, height: 50.0 }), cost: 42.0 }] };
    let base = vec!["100".into(), "50".into()];
    for (axis, expected) in [("xy", (120.0, 60.0)), ("x", (120.0, 50.0)), ("y", (100.0, 60.0))] {
        let next = stock_resize(&doc, &[format!("stock-resize:{axis}:sheet")], &base, [0.0, 0.0], [20.0, 10.0]).unwrap();
        let Nest2dStockOutline::Rectangle(rect) = &next.stock[0].outline else { panic!() };
        assert_eq!((rect.width, rect.height, next.stock[0].cost), (expected.0, expected.1, 42.0));
    }
    assert!(stock_resize(&doc, &["stock-resize:xy:sheet".into()], &base, [0.0, 0.0], [-101.0, 0.0]).is_none());
    assert!(stock_resize(&doc, &["stock-resize:xy:sheet".into()], &["90".into(), "50".into()], [0.0, 0.0], [20.0, 10.0]).is_none());
}
'''
generated = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/🗑️generated")
generated.mkdir(exist_ok=True)
rs = generated / "stock-resize-check.rs"
binary = generated / "stock-resize-check"
rs.write_text(stub + function + test)
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
subprocess.run([str(rustc), "--edition=2021", "--test", str(rs), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
rs.unlink()
binary.unlink()
