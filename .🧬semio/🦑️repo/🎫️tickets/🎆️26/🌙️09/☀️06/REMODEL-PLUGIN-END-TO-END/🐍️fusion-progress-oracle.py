"""🔬 Cross-check the actual progress policy against neutral cases and SQLite."""

import json
import shutil
import sqlite3
import subprocess
from pathlib import Path

root = Path.cwd()
source = root / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🏃️run-job"
text = (source / "🦀️.rs").read_text()
start = text.index("fn progress_report_due(")
end = text.index("\n}\n", start) + 2
policy = text[start:end]
start = text.index("    fn report_moved_progress(")
end = text.index("\n    fn hold_percent(", start)
method = text[start:end].rstrip()
rows = json.loads((source / "📈️progress.json").read_text())
db = sqlite3.connect(":memory:")
tests = []
stages = {"dense": ("Dense", "DenseStereo"), "fusion": ("Fusion", "FusingVolume"), "surface": ("Surface", "ExtractingSurface")}
for row in rows:
    actual = bool(db.execute("select ?1 or (?2 = ?3 and ?2 in ('dense','fusion') and ?4 <> ?5 and ?6)", (row["entered"], row["shown"], row["engine"], row["completed"], row["previous"], row["due"])).fetchone()[0])
    assert actual == row["publish"], row
    b = lambda value: str(value).lower()
    tests.append(f'assert_eq!(progress_report_due(ReconstructionRunStage::{stages[row["shown"]][0]},Some(EngineStage::{stages[row["engine"]][1]}),{b(row["entered"])},{row["completed"]},{row["previous"]},{b(row["due"])}),{b(actual)});')
    shown, engine = stages[row["shown"]][0], stages[row["engine"]][1]
    prior = "None" if row["entered"] else f"Some(ReconstructionRunStage::{shown})"
    tests.append(f'{{let mut j=Job{{stage:ReconstructionRunStage::{shown},engine:Some(Engine(EngineStage::{engine})),published_stage:{prior},dense_reported:{row["previous"]},completed:{row["completed"]},due:{b(row["due"])},writer:Writer(0)}};assert_eq!(j.report_moved_progress(None),{b(actual)});assert_eq!(j.writer.0,{int(actual)});}}')
output = Path(__file__).parent / "🗑️generated/28/fusion-progress-oracle"
output.mkdir(parents=True, exist_ok=True)
program = """#[derive(Clone,Copy,PartialEq,Eq)] enum ReconstructionRunStage {Dense,Fusion,Surface}
#[derive(Clone,Copy,PartialEq,Eq)] enum EngineStage {DenseStereo,FusingVolume,ExtractingSurface}
struct Engine(EngineStage); impl Engine {fn stage(&self)->EngineStage{self.0}}
struct Writer(u32); impl Writer {fn progress(&mut self,_:()){self.0+=1}}
enum ToolRunState {Running}
struct Job {stage:ReconstructionRunStage,engine:Option<Engine>,published_stage:Option<ReconstructionRunStage>,dense_reported:u64,completed:u64,due:bool,writer:Writer}
impl Job {fn stage_progress(&self)->(u64,Option<u64>){(self.completed,None)} fn preview_due(&self,_:Option<u64>)->bool{self.due} fn hold_percent(&mut self){} fn progress(&self,_:ToolRunState){}\n""" + method + "\n}\n" + policy + "\nfn main(){" + "".join(tests) + "}\n"
(output / "main.rs").write_text(program)
subprocess.run([shutil.which("rustc"), "--edition=2021", str(output / "main.rs"), "-o", str(output / "run")], check=True, timeout=30)
subprocess.run([str(output / "run")], check=True, timeout=10)
print(f"{len(rows)} exact source policy and writer-dispatch cases agree with SQLite")
