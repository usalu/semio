/** 🧪️ Executes the actual raster geometry and admission helpers against the shared fixture. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
const [owner, reference = owner] = process.argv.slice(2);
const source = readFileSync(reference + "/🦀️.rs", "utf8");
const { directRaster } = JSON.parse(readFileSync(owner + "/🧫️fixtures/🔣️.json", "utf8"));
const match = source.slice(source.indexOf("pub fn raster_scale("), source.indexOf("/// 🐘️ A file grown past"));
assert.match(match, /fn check_raster\(/u);
const rows = directRaster.map(({ scale, pixels }) => {
  const scaleValue = typeof scale === "number" ? scale.toString() + (Number.isInteger(scale) ? ".0" : "") :
    ({ NaN: "f64::NAN", inf: "f64::INFINITY", "-inf": "f64::NEG_INFINITY" })[scale];
  return "(" + scaleValue + ", " + (pixels ? "Some((" + pixels.join(", ") + "))" : "None") + ")";
}).join(",\n");
const code = 'const MAX_LAYOUT_EXPORT_DIMENSION: u32=16384;\nconst MAX_LAYOUT_EXPORT_SCALE:f64=16.0;\n' +
  'const MAX_LAYOUT_EXPORT_PNG_BYTES:usize=80_000_000;\nconst PROJECTION_MARGIN:f64=0.95;\n' +
  'const LAYOUT_EXPORT_DPI:[u32;4]=[72,150,300,600];\nconst LAYOUT_EXPORT_RASTER_TOO_LARGE:&str="too-large";\n' +
  '#[derive(Debug,PartialEq)] struct Fault(&\\x27static str);\n' +
  'struct FaultOrigin; impl FaultOrigin {const App:()=();}\nstruct FaultCode;\n' +
  'impl FaultCode {fn new(v:&\\x27static str)->&\\x27static str{v}}\n' +
  'impl Fault {fn new(_:(),v:&\\x27static str,_:&str)->Self{Self(v)} fn with_param(self,_:&str,_:String)->Self{self}}\n' +
  'fn resolution_fault()->Fault{Fault("invalid-resolution")}\n' + match +
  'fn main(){ for (scale,pixels) in [' + rows + '] { assert_eq!(raster_size(10.0,11.0,scale),pixels,"{scale}");' +
  'assert_eq!(check_raster([(10.0,11.0)].into_iter(),scale),if pixels.is_some(){Ok(())}else{Err(resolution_fault())},"{scale}");} }\n';
const binary = fileURLToPath(new URL("./🗑️generated/layout-raster-scale-probe" + (process.platform === "win32" ? ".exe" : ""), import.meta.url));
const compile = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "-Awarnings", "-o", binary, "-"], {
  input: code.replaceAll("\\x27", "'"), stdio: ["pipe", "inherit", "inherit"],
});
assert.equal(compile.status, 0, "Rust harness compiled");
const run = spawnSync(binary, [], { stdio: "inherit" });
assert.equal(run.status, 0, "Shared fixture passes the actual production helpers");
console.log("Production Rust verified against " + directRaster.length + " scale cases.");
