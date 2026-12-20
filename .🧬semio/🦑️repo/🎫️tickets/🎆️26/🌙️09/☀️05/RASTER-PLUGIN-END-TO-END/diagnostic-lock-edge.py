from pathlib import Path
import subprocess,tomllib
owner="semio-framework-replication-retained-diagnostic"
edge="semio-framework-value-paged-text"
paths=subprocess.check_output(["rg","--files","--hidden","-g","Cargo.lock","-g","!.cache/**","-g","!.🧬semio/**"],text=True).splitlines()
changed=[]
for name in paths:
 p=Path(name);text=p.read_text();data=tomllib.loads(text);rows=[row for row in data.get("package",[]) if row["name"]==owner];targets=[row for row in data.get("package",[]) if row["name"]==edge]
 if not rows or not targets:continue
 assert len(rows)==len(targets)==1,(name,len(rows),len(targets))
 if edge in rows[0].get("dependencies",[]):continue
 marker=f'name = "{owner}"\n';assert text.count(marker)==1,name
 start=text.index(marker);end=text.find("\n[[package]]",start);end=len(text) if end<0 else end
 block=text[start:end];needle=' "semio-framework-value",\n';assert block.count(needle)==1,name
 replacement=block.replace(needle,needle+f' "{edge}",\n',1);updated=text[:start]+replacement+text[end:];parsed=tomllib.loads(updated)
 old_registry=[r for r in data["package"] if "source" in r];new_registry=[r for r in parsed["package"] if "source" in r];assert old_registry==new_registry,name
 if p.read_text()!=text:raise RuntimeError("concurrent lock edit: "+name)
 p.write_text(updated);changed.append(name)
 print(name)
print("changed",len(changed),"lockfiles; registry rows unchanged")
