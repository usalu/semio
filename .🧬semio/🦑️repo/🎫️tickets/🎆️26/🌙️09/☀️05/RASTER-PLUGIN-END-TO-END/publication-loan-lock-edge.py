from pathlib import Path
import subprocess,tomllib
owner="semio-plugin-composition-publication";base="semio-framework-value-native-decoding";target=base+"-loan"
excluded={"🌎️hub/Cargo.lock","✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock"}
paths=subprocess.check_output(["rg","--files","--hidden","-g","Cargo.lock","-g","!.cache/**","-g","!.🧬semio/**"],text=True).splitlines()
changed=[];missing=[]
for name in paths:
 if name in excluded:continue
 p=Path(name);text=p.read_text();data=tomllib.loads(text);rows=[row for row in data.get("package",[]) if row["name"]==owner];targets=[row for row in data.get("package",[]) if row["name"]==target]
 if not rows:continue
 assert len(rows)==1,name
 deps=rows[0].get("dependencies",[])
 if not targets:missing.append(name);continue
 if base not in deps:continue
 marker=f'name = "{owner}"\n';assert text.count(marker)==1,name
 start=text.index(marker);end=text.find("\n[[package]]",start);end=len(text) if end<0 else end
 block=text[start:end];needle=f' "{base}",\n';assert block.count(needle)==1,name
 replacement=block.replace(needle,"" if target in deps else f' "{target}",\n',1);updated=text[:start]+replacement+text[end:];parsed=tomllib.loads(updated)
 assert [r for r in data["package"] if "source" in r]==[r for r in parsed["package"] if "source" in r],name
 if p.read_text()!=text:raise RuntimeError("concurrent lock edit: "+name)
 p.write_text(updated);changed.append(name);print(name)
print("changed",len(changed),"lockfiles; registry rows unchanged; missing target",len(missing))
for path in missing:print("missing",path)
