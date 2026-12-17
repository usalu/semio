from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "🧰️framework").is_dir())
daemon = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon"
replay = (daemon / "📼️replay/🦀️.rs").read_text()

def function(source, name):
    return re.search(r"^(?:pub )?fn " + name + r"\([^\n]*\n(?:.*\n)*?^}", source, re.MULTILINE).group()

code = "mod ipc { pub fn stable_hash(_: &[u8]) -> u64 { 0 } }\nmod exact {\n"
code += "use std::io::{Read, Seek, SeekFrom}; use std::path::{Path, PathBuf};\n"
code += re.search(r"^pub const SEGMENT_BYTES:.*;$", replay, re.MULTILINE).group() + "\n"
code += function(replay, "log_stem") + "\n"
code += re.search(r"^fn segment_path\(.*$", replay, re.MULTILINE).group() + "\n"
code += function(replay, "segments") + "\n"
code += replay[replay.index("pub struct LogReader"):]
code += """
pub fn probe(root: &Path, layout: &[u64], start: u64, retirement: Option<(u64,u64)>, expected: &[usize], contents: &[u8]) {
    std::fs::create_dir(root).unwrap();
    let stem=log_stem("fixture");
    for (slot, &size) in layout.iter().enumerate() {
        let marker=if slot == 0 {contents[0]} else {contents[1]};
        std::fs::write(segment_path(root,&stem,slot as u64),vec![marker;size as usize]).unwrap();
    }
    let mut reader=LogReader::open(root,"fixture");
    reader.offset=start;
    let mut offset=start;
    if let Some((slot,size))=retirement {
        std::fs::remove_file(segment_path(root,&stem,0)).unwrap();
        std::fs::write(segment_path(root,&stem,slot),vec![contents[1];size as usize]).unwrap();
        offset=slot*SEGMENT_BYTES;
    }
    let mut out=Vec::new();
    for &count in expected {
        out.clear();
        assert_eq!(reader.read(&mut out).unwrap(),count, "{}",root.display());
        assert_eq!(out.len(),count);
        let marker=if offset < SEGMENT_BYTES {contents[0]} else {contents[1]};
        assert!(out.iter().all(|&byte|byte==marker));
        offset+=count as u64;
    }
}
}
fn main(){
 let root=std::env::args_os().nth(1).unwrap();
 let root=std::path::Path::new(&root);
"""
cases = json.loads((ticket / "dashboard-offline-log-vectors.json").read_text())["cases"]
for case in cases:
    retire = case["beforeRead"]
    retire = "None" if retire is None else f"Some(({retire[0]},{retire[1]}))"
    code += f'exact::probe(&root.join({json.dumps(case["name"])}),&{case["layout"]},{case["start"]},{retire},&{case["expected"]},b"{case["padding"]+case["payload"]}");\n'
code += "}\n"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="log-chunk-", dir=generated) as directory:
    binary = Path(directory) / "probe"
    subprocess.run([sys.argv[1], *sys.argv[2:], "--edition=2024", "-o", str(binary), "-"], input=code, text=True, timeout=30, check=True)
    subprocess.run([str(binary), directory], timeout=10, check=True)
print(f"{len(cases)} exact LogReader file traces passed")
