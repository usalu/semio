from pathlib import Path
import os,re,tomllib
base=Path.cwd(); framework=base/"🧰️framework"
manifest=next(p for p in framework.rglob("Cargo.toml") if 'name = "semio-plugin-decl-media"' in p.read_text())
root=manifest.parents[2]; src=root/"📥️original-media"; package=src/"📦️packages"/"🦀️rust"; pkg_manifest=package/"Cargo.toml"; wrapper=src/"📦️owner.rs"
name="semio-plugin-decl-original-media"
need=["semio-framework","semio-framework-hash","semio-framework-job","semio-framework-replication-command-ingress","semio-framework-value","semio-framework-value-persistent"]
index={}
for p in framework.rglob("Cargo.toml"):
 try:
  d=tomllib.loads(p.read_text()); n=d.get("package",{}).get("name")
  if n in need:index[n]=p.parent
 except (OSError,tomllib.TOMLDecodeError):pass
assert set(index)==set(need),set(need)-set(index)
rootfile=root/"🦀️.rs"; rs=rootfile.read_text();old='#[path = "📥️original-media/🦀️.rs"]\npub mod original_media;';assert rs.count(old)==1 and not pkg_manifest.exists()
m=manifest.read_text();assert name not in m
workspace=framework/"Cargo.toml";w=workspace.read_text();oldmember='    "'+str(manifest.parent.relative_to(framework))+'",';newmember='    "'+str(package.relative_to(framework))+'",';assert w.count(oldmember)==1 and newmember not in w
locks=[]
for basepath in [framework,base/"✏️s"]:
 for path in basepath.rglob("Cargo.lock"):
  try:
   text=path.read_text();d=tomllib.loads(text); entries=d.get("package",[]);names={e["name"] for e in entries};row=next((x for x in entries if x["name"]=="semio-plugin-decl-media"),None)
   if row is None:continue
   assert name not in names and set(need).issubset(names) and "serde_json" in names
   hits=list(re.finditer(r"(?ms)^\[\[package\]\]\nname = \"semio-plugin-decl-media\"\n.*?(?=^\[\[package\]\]|\Z)",text));assert len(hits)==1,str(path)
   oldrow=hits[0].group();assert ' "'+name+'",' not in oldrow
   rownew=oldrow.replace('dependencies = [\n','dependencies = [\n "'+name+'",\n',1);assert rownew!=oldrow
   serde=next(x for x in row["dependencies"] if x.split()[0]=="serde_json")
   newdeps=need+[serde];newrow='[[package]]\nname = "'+name+'"\nversion = "0.1.0"\ndependencies = [\n'+''.join(' "'+v+'",\n' for v in sorted(newdeps))+']\n\n'
   output=text[:hits[0].start()]+rownew+newrow+text[hits[0].end():];tomllib.loads(output);locks.append((path,text,output))
  except (OSError,tomllib.TOMLDecodeError):pass
assert len(locks)>100,len(locks)
lines=['[package]',f'workspace = "{os.path.relpath(framework,package)}"',f'name = "{name}"','version = "0.1.0"','edition = "2021"','rust-version.workspace = true','description = "Original media ingress and picker ownership"','','[package.metadata.semio]','role = "framework"','id = "plugin-decl-original-media"','','[package.metadata.semio.rust-source-boundary]','maxSourceBytes = 262144','maxSourceFiles = 32','maxActiveLines = 4000','','[lints]','workspace = true','','[lib]','path = "../../📦️owner.rs"','','[dependencies]']
for dep in need:lines.append(dep+' = { path = "'+os.path.relpath(index[dep],package)+'" }')
lines+=['','[dev-dependencies]','semio-framework-job = { path = "'+os.path.relpath(index["semio-framework-job"],package)+'", features = ["testkit"] }','serde_json = "1.0.140"','']
newmanifest="\n".join(lines);tomllib.loads(newmanifest)
# Check all captured inputs immediately before changing shared state.
assert rootfile.read_text()==rs and manifest.read_text()==m and workspace.read_text()==w
assert all(p.read_text()==before for p,before,_ in locks)
package.mkdir(parents=True,exist_ok=True);pkg_manifest.write_text(newmanifest);wrapper.write_text('//! 📥️ Original media ingress ownership.\n#[path = "🦀️.rs"]\npub mod original_media;\n')
rootfile.write_text(rs.replace(old,'pub use semio_plugin_decl_original_media::original_media;'))
manifest.write_text(m.replace('[dependencies]','[dependencies]\n'+name+' = { path = "../../📥️original-media/📦️packages/🦀️rust" }',1));workspace.write_text(w.replace(oldmember,oldmember+'\n'+newmember,1))
for p,_,out in locks:p.write_text(out)
print("updated",len(locks),"locks",pkg_manifest)
