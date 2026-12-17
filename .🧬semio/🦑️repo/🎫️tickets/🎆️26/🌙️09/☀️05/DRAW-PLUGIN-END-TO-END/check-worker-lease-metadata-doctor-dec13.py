"""🧪 Exercise unreachable lease metadata without opening the real databases."""
from hashlib import sha256
import json
from pathlib import Path
import re
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "worker-lease-metadata-doctor-dec13.zip"
with ZipFile(source) as archive:
    manifest = json.loads(archive.read("stage.json"))
    for path, digest in manifest["outputs"].items():
        assert sha256(archive.read("tree/"+path)).hexdigest() == digest
    paths = json.loads((ticket / "worker-lease-doctor-paths-dec13.json").read_text())
    body = archive.read("tree/"+paths[0]).decode()
    metadata_schema = json.loads(archive.read("tree/"+paths[-1]))
    fact_schema = json.loads(archive.read("tree/"+paths[2]))
    rules = json.loads(archive.read("tree/"+paths[3]))
    analysis = archive.read("tree/"+paths[1]).decode()

assert fact_schema["definitions"]["PartitionFacts"]["properties"]["leaseMetadata"]["const"] == "unreachable"
assert "storage.lease-metadata-unreachable" in analysis
assert rules["storage.lease-metadata-unreachable"]["fix"]["kind"] == "ask"
headroom_name = metadata_schema["properties"]["filename"]["const"]
start = body.index("fn lease_metadata_unreachable(")
end = body.index("fn partition(ctx:",start)
probe = re.sub(r'include_str!\("[^"\n]+"\)', '"fixture"', body[start:end])
fixtures = json.loads((ticket/"worker-lease-metadata-health-dec13.json").read_text())
call = {
    "regular":"Ok(true)", "foreign":"Ok(false)", "missing":"Err(ErrorKind::NotFound)", "error":"Err(ErrorKind::Other)",
}
boolean = lambda value: str(value).lower()
cases = "\n".join(
    f'check({json.dumps(row["id"])},[{",".join(call[case] for case in row["lookups"])}],'
    f'[{",".join(map(boolean,row["advertised"]))}],{boolean(row["unreachable"])});' for row in fixtures
)
prelude = r"""
use std::{fs, path::Path, io::ErrorKind, collections::VecDeque};
enum Json { Null }
impl Json {
    fn parse(_: &str) -> Option<Json> { Some(Json::Null) }
    fn g(&self, _: &str) -> &Self { self }
    fn as_str(&self) -> Option<&str> { Some(HEADROOM) }
}
"""
code = prelude.replace("HEADROOM",json.dumps(headroom_name)) + probe + r"""
fn check(id: &str, observed: [Result<bool, ErrorKind>;2], listed: [bool;2], expected: bool) {
    let mut observation=VecDeque::from(observed);
    let mut remaining=listed.into_iter().zip(observed).filter(|(_,r)| matches!(r,Err(ErrorKind::NotFound)));
    assert_eq!(lease_metadata_unreachable(|| observation.pop_front().unwrap(), || remaining.next().unwrap().0),expected,"{id}");
}
fn main() {
    CASES
    for argument in std::env::args_os().skip(1) {
        println!("{}", probe_lease_metadata(Path::new(&argument)));
    }
}
""".replace("CASES", cases)
out = generated / "lmd"
out.mkdir(exist_ok=True)
entry = out / "probe.rs"
entry.write_text(code)
binary = out / "probe"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
cold = out / "cold"
ready = out / "ready"
cold.mkdir(exist_ok=True)
ready.mkdir(exist_ok=True)
(ready/headroom_name).touch()
live = Path(".cache/b/l/m/data").resolve()
result = subprocess.run([binary, cold, ready, live],text=True,capture_output=True,check=True)
baseline_cold, baseline_ready, observed_live = result.stdout.splitlines()
assert [baseline_cold, baseline_ready] == ["false","false"]
print("Staged probe live lease metadata unreachable:",observed_live)
with sqlite3.connect(":memory:") as db:
    for row in fixtures:
        events=list(zip(row["lookups"],row["advertised"]))
        result=db.execute("""with samples(result,visible) as (values (?,?),(?,?))
            select min(case when result='regular' then 0 when result='missing' then visible else 1 end) from samples""",
            [value for event in events for value in event]).fetchone()[0]
        assert bool(result) == row["unreachable"], row["id"]
print(f"{len(fixtures)} Rust decisions matched the independent SQLite fixture")
