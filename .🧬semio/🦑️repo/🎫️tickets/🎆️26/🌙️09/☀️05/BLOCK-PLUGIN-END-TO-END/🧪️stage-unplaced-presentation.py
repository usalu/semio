from pathlib import Path
import difflib,re
base=Path(__file__).parent
source=base/"🗑️generated/🧩️puzzle5d-presentation-incomplete.patch"
target=base/"🗑️generated/🧩️puzzle5d-unplaced-presentation-guarded.patch"
lines=source.read_text().splitlines(keepends=True);i=0;changes=[]
while i<len(lines):
 assert lines[i].startswith("--- a/");path=Path(lines[i][6:].rstrip());i+=2;original=path.read_text();old=original.splitlines(keepends=True);new=[];at=0
 while i<len(lines) and lines[i].startswith("@@"):
  m=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",lines[i]);assert m;start=int(m.group(1))-1;new.extend(old[at:start]);at=start;i+=1
  while i<len(lines) and not lines[i].startswith(("@@","--- a/")):
   line=lines[i];tag=line[:1];body=line[1:];assert tag in (" ","+","-")
   if tag in (" ","-"):assert at<len(old) and old[at]==body,(path,at+1);at+=1
   if tag in (" ","+"):new.append(body)
   i+=1
 new.extend(old[at:]);text="".join(new)
 if str(path).endswith("🚪️io/📇️routes/🔀️hubs/🦀️.rs"):
  before="""    let diagnostics = lost.then(|| warning("puzzle5d.block5d.detail-dropped", "block variant, attributes and authors were not imported")).into_iter().collect();
    (snapshot, diagnostics)"""
  after="""    let mut diagnostics: Vec<_> = lost.then(|| warning("puzzle5d.block5d.detail-dropped", "block variant, attributes and authors were not imported")).into_iter().collect();
    if block.camera2d != Default::default() || block.camera3d != Default::default() || block.meta != Default::default() {
        diagnostics.push(warning("puzzle5d.block5d.source-view-dropped", "block camera and metadata are not retained by the puzzle catalog"));
    }
    if block.grip_kinds.iter().any(|kind| !kind.default_rope_kind.is_empty()) {
        diagnostics.push(warning("puzzle5d.block5d.rope-unresolved", "the referenced rope kinds were not supplied by the block"));
    }
    if block.representations.iter().any(|representation| representation.mesh_url.as_deref().is_some_and(|url| !url.is_empty())) {
        diagnostics.push(warning("puzzle5d.block5d.mesh-not-owned", "the puzzle catalog retains mesh references without copying their bytes"));
    }
    (snapshot, diagnostics)"""
  assert text.count(before)==1;text=text.replace(before,after,1)
 if str(path).endswith("🚪️io/📇️routes/🔀️hubs/🧪️tests/🦀️.rs"):
  before="""        let (puzzle, _): (Snapshot, _) = run(BLOCK, NATIVE, &source).await;
        let (back, _): (Block5dSnapshot, _) = run(NATIVE, BLOCK, &puzzle).await;
        assert_eq!((&back.part_2d, &back.part_3d), (&source.part_2d, &source.part_3d), "{suffix}");"""
  after="""        let (puzzle, diagnostics): (Snapshot, _) = run(BLOCK, NATIVE, &source).await;
        assert!(diagnostics.iter().any(|code| code == "puzzle5d.block5d.source-view-dropped"), "{suffix}");
        assert!(diagnostics.iter().any(|code| code == "puzzle5d.block5d.rope-unresolved"), "{suffix}");
        assert!(diagnostics.iter().any(|code| code == "puzzle5d.block5d.mesh-not-owned"), "{suffix}");
        let (back, _): (Block5dSnapshot, _) = run(NATIVE, BLOCK, &puzzle).await;
        assert_eq!((&back.part_2d, &back.part_3d), (&source.part_2d, &source.part_3d), "{suffix}");
        assert_eq!(back.grips, source.grips, "{suffix}");"""
  assert text.count(before)==1;text=text.replace(before,after,1)
 changes.append((path,original,text))
target.write_text("".join("".join(difflib.unified_diff(a.splitlines(True),b.splitlines(True),fromfile="a/"+str(p),tofile="b/"+str(p))) for p,a,b in changes))
print("guarded files:",len(changes),"patch bytes:",target.stat().st_size)

if "--parse" in __import__("sys").argv:
 import json,subprocess
 for path,_,body in changes:
  if path.suffix==".rs":
   result=subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2024","-Zunpretty=ast-tree","-"],input=body,text=True,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
   assert result.returncode==0,(path,result.stderr)
  elif path.suffix==".json": json.loads(body)
 print("candidate Rust syntax and JSON parse passed")
