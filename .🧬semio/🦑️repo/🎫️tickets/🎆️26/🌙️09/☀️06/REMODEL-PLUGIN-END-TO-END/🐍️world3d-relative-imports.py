from pathlib import Path
import re
root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost")
missing={}
for p in root.rglob("*"):
 if p.suffix not in (".ts",".tsx",".js") or not p.is_file() or "🧪️tests" in p.parts or "📖️stories" in p.parts:continue
 for match in re.finditer(r"(?:from\s*|import\s*\()\s*[\"\x27](\.{1,2}/[^\"\x27]+)[\"\x27]",p.read_text(errors="replace")):
  target=(p.parent/match.group(1).split("?")[0]).resolve()
  candidates=[target,Path(str(target)+".ts"),Path(str(target)+".tsx"),target/"index.ts",target/"🟦️.ts",target/"🟦️.tsx"]
  if not any(candidate.is_file() for candidate in candidates):missing.setdefault(str(target.relative_to(root.resolve())),set()).add(str(p.relative_to(root)))
print("missing distinct production relative imports:",len(missing))
for target,consumers in sorted(missing.items()):print(target,"<-",", ".join(sorted(consumers)))
