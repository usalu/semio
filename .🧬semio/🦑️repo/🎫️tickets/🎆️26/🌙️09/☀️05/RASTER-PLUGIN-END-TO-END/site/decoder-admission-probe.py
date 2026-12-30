from pathlib import Path
import argparse, subprocess, tempfile, os

p = argparse.ArgumentParser()
p.add_argument("--rustc", required=True)
a = p.parse_args()
root = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
source = root / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs"
text = source.read_text()
gated = "if !self.decoder_ready" in text and "self.decoder_ready=ready" in text
program = r"""
struct Input { bytes: Vec<u8> }
struct Job { input: Input }
struct Owner { source: Option<Input>, job: Option<Job>, pending: bool, ready: bool, decoded: usize }
impl Owner {
 fn new() -> Self { Self { source: Some(Input { bytes: vec![65,66,67] }), job: None, pending: false, ready: false, decoded: 0 } }
 fn admit(&mut self, deadline: bool) -> bool {
  if self.job.is_none() { self.job = Some(Job { input: self.source.take().unwrap() }); self.pending = true; }
  if deadline { return false; }
  self.pending = false; true
 }
 fn step(&mut self, deadline: bool) {
  if GATED { if !self.ready { self.ready = self.admit(deadline); return; } }
  else if self.job.is_none() { self.admit(deadline); return; }
  assert!(!self.pending, "decoder advanced before admission settled");
  self.decoded += self.job.as_ref().unwrap().input.bytes.len();
 }
}
fn main() {
 let mut x = Owner::new(); let original = x.source.as_ref().unwrap().bytes.as_ptr();
 x.step(true); assert!(x.source.is_none()); assert_eq!(x.job.as_ref().unwrap().input.bytes.as_ptr(), original);
 x.step(false); assert_eq!(x.decoded, 0); assert!(!x.pending);
 x.step(false); assert_eq!(x.decoded, 3);
 println!("interrupted receipt settled before borrowed input use; original allocation retained");
}
""".replace("GATED", str(gated).lower())
generated = Path(__file__).parent.parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 f = Path(d) / "probe.rs"; f.write_text(program)
 exe = Path(d) / ("probe.exe" if os.name == "nt" else "probe")
 subprocess.run([a.rustc, str(f), "-o", str(exe)], check=True)
 subprocess.run([str(exe)], check=True)
