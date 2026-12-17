"""🧪 Verify the exact entrypoint's scoped Git capture against neutral outcomes."""

from pathlib import Path
import json
import os
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
vectors = json.loads((ticket / "tool-spawns-git-capture.json").read_bytes())
entry = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚪️entrypoint/tool_spawns.rs")
text = entry.read_text()
begin = text.index("fn git_files(")
end = text.index("\n}\n", begin) + 2
source = text[begin:end]
cases = []
for case in vectors:
    name, ready, captured, status, overflow, timed_out, signal, cancelled, expected = case
    if cancelled:
        actual = "130"
    elif not ready or not captured:
        actual = "fallback"
    elif signal:
        actual = str(128 + signal)
    else:
        actual = "listing" if (status, overflow, timed_out) == (0, False, False) else "fallback"
    assert actual == expected, name
    fields = [json.dumps(value) for value in (name, ready, captured, status, overflow, timed_out, signal, cancelled, expected)]
    cases.append("Case(" + ",".join(fields) + ")")

harness = r"""
use std::{path::Path, process::Command, sync::atomic::{AtomicUsize,Ordering}, time::Duration};
struct Case(&'static str,bool,bool,i32,bool,bool,i32,bool,&'static str);
struct Captured { exit:Option<i32>, interruption:Option<i32>, overflow:bool, timed_out:bool, stdout:Vec<u8> }
const CASES:&[Case]=&[""" + ",".join(cases) + r"""];
static CURRENT:AtomicUsize=AtomicUsize::new(0);
fn active()->&'static Case { &CASES[CURRENT.load(Ordering::Relaxed)] }
mod tools {
    pub fn prepare_light_probe(_: &std::path::Path, _: &std::path::Path, tool:&str, args:&[String], _:&[String])->Option<std::process::Command> {
        assert_eq!(tool,"git");
        assert_eq!(args,["ls-files","-z"]);
        super::active().1.then(||std::process::Command::new(tool))
    }
}
fn capture_output_scoped(_:Command,_:Duration,bound:usize,s:Option<&(dyn Fn()->bool+Sync)>,mut progress:impl FnMut()+Send)
    ->std::io::Result<Captured> {
    let c=active();
    assert_eq!(bound,512*1024*1024);
    assert_eq!(s.unwrap()(),c.7);
    progress();
    if !c.2 { return Err(std::io::ErrorKind::Other.into()); }
    Ok(Captured{exit:Some(c.3),overflow:c.4,timed_out:c.5,interruption:(c.6!=0).then_some(c.6),stdout:b"file\0".to_vec()})
}
mod entrypoint {
    pub mod selected {
        use super::super::*;
        """ + source + r"""
        pub fn run() {
            for (index,c) in CASES.iter().enumerate() {
                CURRENT.store(index,Ordering::Relaxed);
                let actual=git_files(Path::new("."),&["ls-files".to_owned(),"-z".to_owned()],&[],&||c.7,&||{});
                let observed=match actual {
                    Ok(Some(bytes)) => { assert_eq!(bytes,b"file\0"); "listing".to_owned() },
                    Ok(None) => "fallback".to_owned(),
                    Err(code) => code.to_string(),
                };
                assert_eq!(observed,c.8,"{}",c.0);
            }
            println!("{} Git capture outcomes matched both implementations",CASES.len());
        }
    }
}
fn main(){entrypoint::selected::run();}
"""
with tempfile.TemporaryDirectory(prefix="git-capture-", dir=ticket / "🗑️generated") as scratch:
    executable = Path(scratch) / ("probe.exe" if os.name == "nt" else "probe")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-", "-o", executable],
                   input=harness, text=True, check=True)
    subprocess.run([executable], check=True)
