"""📖 Compare the compiled bilingual root appendix with independently formatted catalogue rows."""
from pathlib import Path
import json, sqlite3, subprocess, sys
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
out=g/"compiled-native-root"
out.mkdir(exist_ok=True)
deps=g/"entry/debug/deps"
cli=next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/⌨️cli"))
module=next(cli.glob("🧭*/📖*help/🏭*/🦀*"))
tree=json.loads(next(cli.glob("🧭*/*command-tree/root.json")).read_bytes())
registry=json.loads(next(cli.parent.glob("🚀*/*registry/🔣️.json")).read_bytes())
catalog=json.loads(next(cli.parent.glob("📚*/🏗*/⚙*operations/🔣️catalog.json")).read_bytes())
rust=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
driver=out/"main.rs"
build=next(cli.glob("📦*/🦀*/build.rs"))
import re
inputs=[(build.parent/path).resolve(strict=True) for path in re.findall(r'include_str!\("([^"]+)"\)',build.read_text())]
assert len(inputs)==2
driver.write_text('#[path='+json.dumps(str(module),ensure_ascii=False)+'] mod help; fn main(){help::write(std::path::Path::new("."),'+",".join("include_str!("+json.dumps(str(path),ensure_ascii=False)+")" for path in inputs)+");}")
lib=max(deps.glob("libserde_json-*.rlib"),key=lambda p:p.stat().st_mtime)
subprocess.run([rust,"--edition=2021","--crate-name","root_help_generator","-L","dependency="+str(deps),"--extern","serde_json="+str(lib),str(driver),"-o",out/"generate"],check=True)
subprocess.run([out/"generate"],cwd=out,check=True)
driver.write_text('include!("build-help.rs"); fn main(){let l=std::env::args().nth(1).unwrap();let (page,words)=root_appendix(&l);println!("{words}");print!("{page}");}')
subprocess.run([rust,"--edition=2021","--crate-name","root_help_read",driver,"-o",out/"read"],check=True)
db=sqlite3.connect(":memory:")
for language in ["en","de"]:
 rows=[(r["usage"],r["summary"][language]) for r in tree]
 for key in ["helpDashboard","helpOsMcp"]:
  usage,summary=registry["messages"][key][language].split("   ",1);rows.append((usage,summary.lstrip()))
 width=max(len(k) for k,v in rows)
 appendix="\n".join([registry["messages"]["helpNative"][language],*[f"  {k:<{width}}  {v}" for k,v in rows]])
 names=[r["name"] for r in catalog["operations"]]+[k.split()[0] for k,v in rows]
 known=db.execute("select group_concat(value, ', ') from (select distinct value from json_each(?) order by value)",(json.dumps(names),)).fetchone()[0]
 actual=subprocess.check_output([out/"read",language],text=True);assert actual==known+"\n"+appendix
 if len(sys.argv)==2:
  reference=Path(sys.argv[1]).resolve(strict=True)
  reply=subprocess.run([reference,"--lang="+language,"--help"],capture_output=True,text=True,timeout=15,check=True)
  assert reply.stdout.rstrip().endswith(appendix)
 print(language,len(set(names)),"known commands",len(rows),"native rows")
