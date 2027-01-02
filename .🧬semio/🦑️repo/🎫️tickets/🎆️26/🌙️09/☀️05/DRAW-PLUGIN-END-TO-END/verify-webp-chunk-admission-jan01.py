"""🕸️ Replay neutral WebP chunk probes against native Rust admission code."""
import base64
import json
from pathlib import Path
import subprocess
import sys
import tempfile

path = Path(sys.argv[1])
generated = Path(sys.argv[2])
source = path / "🦀️.rs"
fixtures = path / "🧪️tests" / "🧫️fixtures"
fixture = json.loads((fixtures / "still-chunks.json").read_text())
corpus = json.loads((fixtures / "🔣️.json").read_text())
base = base64.b64decode(next(row["base64"] for row in corpus["cases"] if row["name"] == fixture["base"]))

def fragment(code, opening, following):
    start = code.index(opening)
    return code[start:code.index(following, start)]

def harness(code):
    contract = Path("🧰️framework/🔨️modules/🌱️value/📦️paged/📖️read/🎟️.rs").resolve()
    octets = f'#[path={json.dumps(str(contract), ensure_ascii=False)}] mod octets;\nuse octets::ByteReadSource;\n'
    return octets + """
use std::{env,fs};
#[derive(Debug)]
enum DecodeError { Invalid(&'static str), Unsupported(&'static str) }
struct RasterSource { data:Vec<u8>, max_pixels:usize }
#[derive(Default)]
struct Lossless;
impl Lossless { fn begin(&mut self, _:usize, _:usize) {} }
struct WebpDecodeJob {
 input:RasterSource, source:Vec<u8>, max_pixels:usize, phase:&'static str, riff_limit:usize, at:usize, chunks:usize, stream:usize,
 stream_end:usize, lossless_stream:bool, canvas:Option<(u32,u32)>, exif:Option<(usize,usize)>, alpha:usize, alpha_end:usize, lossless:Lossless,
}
""" + fragment(code, "const INVALID:", "const ALPHA:") + fragment(code, "const MAXIMUM_CHUNKS:", "/// 🧭️ The TIFF") + """
impl WebpDecodeJob {
""" + fragment(code, " fn walk(", " fn alpha_start(") + """
}
fn main() {
 let data=fs::read(env::args_os().nth(1).unwrap()).unwrap();
 let mut job=WebpDecodeJob{
  input:RasterSource{data:data.clone(),max_pixels:1<<24},source:data,max_pixels:1<<24,phase:"chunks",riff_limit:0,at:12,chunks:0,stream:0,stream_end:0,
  lossless_stream:false,canvas:None,exif:None,alpha:0,alpha_end:0,lossless:Lossless,
 };
 for _ in 0..4100 {
  let decision=match job.walk() {
   Err(DecodeError::Invalid(reason)) if reason.starts_with("The WebP file ends")=>"truncated",
   Err(DecodeError::Invalid(_))=>"invalid",
   Err(DecodeError::Unsupported(reason)) if reason.starts_with("Animated WebP")=>"animated",
   Err(DecodeError::Unsupported(_))=>"unsupported",
   Ok(()) if job.phase!="chunks"=>"valid",
   Ok(())=>continue,
  };
  println!("verdict={decision}");
  return;
 }
 panic!("RIFF admission did not terminate");
}
"""

def run(*arguments):
    return subprocess.run(arguments, check=True, text=True, capture_output=True).stdout

baseline = run("repo", "tools", "exec", "--light", "git", "--", "show", "HEAD:" + str(source))
current = source.read_text()
observed = {"before": [], "after": []}
with tempfile.TemporaryDirectory(prefix="wr-", dir=generated) as temp:
    temp = Path(temp)
    inputs = []
    for index, row in enumerate(fixture["cases"]):
        extra = bytes.fromhex(row["hex"])
        data = bytearray(base[:12] + extra + base[12:] if row["placement"] == "before" else base + extra)
        if row["placement"] != "outside":
            data[4:8] = (len(data) - 8).to_bytes(4, "little")
        argument = temp / str(index)
        argument.write_bytes(data)
        inputs.append(argument)
    for name, code in [("before", baseline), ("after", current)]:
        script = temp / (name + ".rs")
        executable = temp / name
        script.write_text(harness(code))
        run("repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-A", "dead_code", str(script), "-o", str(executable))
        for row, argument in zip(fixture["cases"], inputs, strict=True):
            output = run("repo", "tools", "exec", "--light", "python", "--", "-B", "-c",
                         "import subprocess,sys;subprocess.run(sys.argv[1:],check=True)", str(executable), str(argument))
            actual = next(line.split("=", 1)[1] for line in output.splitlines() if line.startswith("verdict="))
            observed[name].append(actual)
            print(name, row["name"], actual)
expected = [row["outcome"] for row in fixture["cases"]]
assert observed["before"] != expected
assert observed["after"] == expected, observed
