import pathlib, subprocess
root = pathlib.Path.cwd()
source = root / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧵️mesh-formats/📋️report/🦀️.rs"
out = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/🗑️generated"
out.mkdir(exist_ok=True)
rs, binary = out / "spatial-report.rs", out / "spatial-report"
rs.write_text("""#![allow(dead_code)]
#[derive(PartialEq, Clone, Copy)] enum Locale { En, De }
#[derive(Debug)] enum CodecError { NonFinite {at:usize}, Negative {at:usize}, UnknownContainer {at:usize} }
struct Pose; impl Pose { fn apply(&self, x:[f64;3])->Result<[f64;3],CodecError>{Ok(x)} }
struct PlacedItem { container_id:String, container_copy:u32, mass:f64, volume:f64, pose:Pose, centre_of_mass:[f64;3] }
#[path = "SOURCE"] mod report;
fn main() {
 let mut r = report::packing_report(&[], &[], &[]).unwrap();
 r.subset_volume = Some(report::SubsetVolume { packed:6000.0, target:7000.0 });
 assert!(report::report_json(&r).contains(r#"\"subsetVolume\":{\"packed\":6000,\"target\":7000}"#));
 assert!(report::report_text(&r, Locale::En).contains("6000.00 / 7000.00 mm³"));
 assert!(report::report_text(&r, Locale::De).contains("6000,00 / 7000,00 mm³"));
 r.subset_volume = None; assert!(!report::report_json(&r).contains("subsetVolume"));
}
""".replace("SOURCE", str(source)))
try:
 subprocess.run(["rustc", "--edition=2021", str(rs), "-o", str(binary)], check=True)
 subprocess.run([str(binary)], check=True)
finally:
 rs.unlink(missing_ok=True); binary.unlink(missing_ok=True)
