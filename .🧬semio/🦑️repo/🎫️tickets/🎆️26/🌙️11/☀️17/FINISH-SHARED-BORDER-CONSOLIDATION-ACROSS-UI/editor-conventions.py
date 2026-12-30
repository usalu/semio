from pathlib import Path
import os,re
t=Path(__file__).parent
def read(p):return p.read_text()
import collections
def sources(root):
 for base,dirs,names in os.walk(root):
  dirs[:]=[d for d in dirs if not any(k in d for k in ['target','generated','node_modules','🧪️tests','.cache','vendor','fixtures'])]
  for n in names:
   if not n.endswith('.rs'):continue
   p=Path(base)/n
   if p.stat().st_size>1200000:continue
   yield p,read(p)

groups={"Window and app state":r"active_(?:utility|tool)_id|pub struct (?:Window)?ViewState","Container spacing":r"\.gap\(\s*(?:\w+::)*SpaceToken::(?!None)","Scope fallbacks":r"active_(?:utility|tool)_id[\s\S]{0,105}active_(?:tool|utility)_id"}
hits={k:[] for k in groups}
for root in (Path("✏️s/🔌️plugins"),Path("🧰️framework/🔨️modules"),Path("🧰️framework/🛍️products/💻️os")):
 for p,s in sources(root):
  for key,pattern in groups.items():
   for match in re.finditer(pattern,s):
    line=s.count("\n",0,match.start())+1
    code=s[match.start():].splitlines()[0][:130]
    hits[key].append(f"- [{p.parent.name}/{p.name}]({os.path.relpath(p,t)}) L{line} `{code}`")
Path(__file__).with_suffix(".md").write_text("# Rust editor convention review\n\nThe entries below are candidates for review, including declarations and independent reads of both registers. Tests, generated files and dependencies are excluded.\n"+"".join(f"\n## {k} ({len(v)})\n\n"+"\n".join(v)+"\n" for k,v in hits.items()))
