from pathlib import Path
import re, os
pattern = re.compile(r'modeUtilityWrites|ModeUtilityMemory|mode[-_ ]shared|mode_shared_utilit|mode_utility_writes|mode_shared_tool|shared (?:paint )?utilit(?:y|ies) (?:in|across|between)|(?:group|group_id)(?:\?\.|\.)?(?:as_deref\(\))? ?===? ?(?:active_?|focused_?)?mode|mode(?:_?id)? ?===? ?(?:utility|item)\.group',re.I)
for root in Path(".").iterdir():
 if not root.is_dir() or root.name.startswith(".") or root.name in ["node_modules","Users","bin","d","🗑️generated"]:continue
 for parent,dirs,names in os.walk(root):
  dirs[:]=[d for d in dirs if not d.startswith(".") and d not in ("node_modules","target","dist","🗑️generated","build")]
  for name in names:
   if not name.endswith((".ts",".tsx",".rs",".md",".go",".cs",".py",".json",".js")):continue
   p=Path(parent)/name
   if p.is_symlink() or p.stat().st_size>1500000:continue
   src=p.read_text(errors="replace")
   if pattern.search(src):
    for i,line in enumerate(src.splitlines(),1):
     if pattern.search(line): print(p,i,line.strip()[:165])
