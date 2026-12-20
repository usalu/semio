from pathlib import Path
import json
import sqlite3
import subprocess
import sys
import tempfile

capacity, ticket, rustc = map(Path, sys.argv[1:])
outcome = (capacity / "📐️estimates/✍️outcome").resolve()
identity = (capacity.parent.parent / "🔖️identity/🦀️.rs").resolve()
fixture = json.loads((outcome / "🧪️tests/tree-link.json").read_text())
module = outcome / "🔖️footprint-birth/🦀️.rs"
footprint = outcome / "footprint.rs"

db = sqlite3.connect(":memory:")
code = [f"#[path={json.dumps(str(module), ensure_ascii=False)}] mod snapshot;",
        f"#[path={json.dumps(str(footprint), ensure_ascii=False)}] mod footprint;",
        "use semio_framework_process_identity::Birth;",
        "trait ProcessMemory { fn bytes(&mut self, pid: u32) -> Option<u64>;",
        "fn follows(&mut self, parent: u32, child: u32) -> Option<bool>;",
        "fn stable(&self, stopped: &dyn Fn() -> bool) -> bool; }",
        '''fn main() {
 if std::env::args().nth(1).as_deref()==Some("child") {
  let mut bytes=vec![0u8;8*1024*1024];
  for page in bytes.chunks_mut(4096) { page[0]=1; }
  println!("ready");
  std::io::Read::read_to_end(&mut std::io::stdin(), &mut Vec::new()).unwrap();
  std::hint::black_box(bytes);
  return;
 }''']
for row in fixture:
    observed = db.execute(
        """with before as (select value->>0 as pid,value->>1 as parent,value->>2 as birth from json_each(?1)),
                 after as (select value->>0 as pid,value->>1 as parent,value->>2 as birth from json_each(?2))
           select sum(value) from json_each(?3)
           where (select count(*) from before natural join after)=3
             and exists (select 1 from before a join before b on a.pid=11 and b.pid=10 and a.parent=b.pid and a.birth>=b.birth)
             and exists (select 1 from before a join before b on a.pid=12 and b.pid=11 and a.parent=b.pid and a.birth>=b.birth)""",
        tuple(json.dumps(row[key]) for key in ("before", "after", "bytes")),
    ).fetchone()[0]
    assert observed == row["expected"], row
    def tuples(key):
        return "[" + ",".join(f"({pid}u32,Birth{{parent:{ppid},start_ms:{start}}})" for pid, ppid, start in row[key]) + "]"
    expected = "None" if row["expected"] is None else f"Some({row['expected']})"
    code.append(f'''
 {{
  let before={tuples("before")};let after={tuples("after")};let bytes={row["bytes"]};
  let used=std::cell::RefCell::new(std::collections::BTreeSet::new());
  let observe=|pid| {{
   let fresh=used.borrow_mut().insert(pid);
   let epoch=if fresh{{before.as_slice()}}else{{after.as_slice()}};
   epoch.iter().find(|row| row.0==pid).map(|row| row.1)
  }};
  let mut meter=snapshot::Snapshot::new(observe,|pid| bytes.get((pid-10) as usize).copied());
  let result=(|| {{
   let root=meter.bytes(10)?;
   assert!(meter.follows(10,11)?);
   let first=meter.bytes(11)?;
   assert!(meter.follows(11,12)?);
   let second=meter.bytes(12)?;
   meter.stable(&||false).then_some(root+first+second)
  }})();
  assert_eq!(result,{expected}, {json.dumps(row["id"])});
 }}
''')
receipt = (capacity / "🎫️gate/📜️receipt").resolve()
states = json.loads((receipt / "🧪️tests/memory-observation.json").read_text())
module = receipt / "footprint-sample.rs"
code.insert(1, f"#[path={json.dumps(str(module), ensure_ascii=False)}] mod footprint_sample;")
def option(value):
    return "None" if value is None else f"Some({value}u64)"
for row in states:
    result = db.execute(
        """select case when ?1='unmeasured' then ?2 when ?1='measured' and not ?3 then ?4 end,
                  case when ?1='measured' and not ?3 then ?4 end""",
        (row["kind"], row["previous"], row["overlap"], row.get("megabytes")),
    ).fetchone()
    assert result == (row["expected"], row["learned"]), row
    state = {"unmeasured": "Unmeasured", "unknown": "Unknown", "measured": f'Measured({row.get("megabytes")})'}[row["kind"]]
    code.append(f"""
 {{
  use footprint_sample::FootprintSample;
  let observation=FootprintSample::{state};
  if observation!=FootprintSample::Unmeasured {{
   assert_eq!(observation,FootprintSample::from_attempt({option(row.get("megabytes"))}));
  }}
  let credit=observation.attributable({str(row["overlap"]).lower()});
  let publication=if observation==FootprintSample::Unmeasured {{{option(row["previous"])}}} else {{credit}};
  assert_eq!(publication,{option(row["expected"])});
  assert_eq!(credit,{option(row["learned"])});
 }}
""")

code.append('''
 use std::{io::BufRead,process::{Command,Stdio}};
 let mut child=Command::new(std::env::current_exe().unwrap()).arg("child").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
 let mut ready=String::new();
 std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut ready).unwrap();
 let sample=footprint::trees(&[std::process::id()],600,&||false);
 drop(child.stdin.take());
 assert!(child.wait().unwrap().success());
 assert_eq!(ready.trim(),"ready");
 assert!(sample.is_some_and(|size|size>=8),"{sample:?}");
 assert_eq!(footprint::trees(&[std::process::id()],600,&||true),None);
 println!("managed process tree measured: {} MiB",sample.unwrap());
}
''')
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="footprint-link-", dir=generated) as scratch:
    scratch = Path(scratch)
    driver = scratch / "probe.rs"
    archive = scratch / "libsemio_framework_process_identity.rlib"
    executable = scratch / ("probe.exe" if sys.platform == "win32" else "probe")
    driver.write_text("\n".join(code))
    subprocess.run([rustc, "--edition=2021", "--crate-type=rlib", "--crate-name=semio_framework_process_identity", identity, "-o", archive], check=True)
    subprocess.run([rustc, "--edition=2021", driver, "--extern", f"semio_framework_process_identity={archive}", "-o", executable], check=True)
    subprocess.run([executable], check=True, timeout=15)
print(f"Rust production Unix sampler, receipt credit selection, and SQLite agreed on {len(fixture)+len(states)} fixture cases")
