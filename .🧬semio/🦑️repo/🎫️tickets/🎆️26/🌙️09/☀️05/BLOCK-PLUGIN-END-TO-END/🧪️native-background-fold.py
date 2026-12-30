from pathlib import Path
from tempfile import TemporaryDirectory
import json, os, shutil, subprocess
root=Path.cwd()/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
path=next(root.rglob("🛰️background-settle/🦀️.rs")); source=path.read_text()
requests=json.loads(path.with_name("background-fold.json").read_text())["requests"]
start=source.index("fn split_background_turn(")
end=source.index("\n}", start)+2
method=source[start:end]
program=r'''
#[derive(Debug,PartialEq)] struct Event(u8);
#[derive(Debug,PartialEq)] enum Effect { Guest(u8), Other(u8) }
#[derive(Debug)] struct ExchangeOutcome { frames: Vec<u8>, surfaces: Vec<u8>, effects: Vec<Effect>, command_ingress: u8, typed_results: Vec<u8> }
fn serve_guest_blob(effect:&Effect)->Option<Event>{match effect {Effect::Guest(n)=>Some(Event(*n)),_=>None}}
METHOD
fn main(){
 let outcome=ExchangeOutcome {frames:vec![1],surfaces:vec![2],effects:vec![Effect::Other(3),Effect::Guest(FIRST),Effect::Other(5),Effect::Guest(SECOND)],command_ingress:7,typed_results:vec![8]};
 let (outcome,completions)=split_background_turn(outcome);
 assert_eq!(outcome.frames,vec![1]);assert_eq!(outcome.surfaces,vec![2]);assert_eq!(outcome.command_ingress,7);assert_eq!(outcome.typed_results,vec![8]);
 assert_eq!(outcome.effects,vec![Effect::Other(3),Effect::Other(5)]);assert_eq!(completions,vec![vec![Event(FIRST)],vec![Event(SECOND)]]);
}
'''.replace("METHOD",method).replace("FIRST",str(requests[0])).replace("SECOND",str(requests[1]))
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-background-fold-",dir=generated) as work:
 src=Path(work)/"main.rs";exe=Path(work)/("check.exe" if os.name=="nt" else "check");src.write_text(program)
 rustc=shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
 subprocess.run([rustc,"--edition=2024",src,"-o",exe],check=True);subprocess.run([exe],check=True)
