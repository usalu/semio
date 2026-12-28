from pathlib import Path
import json,subprocess
b=Path(__file__).parent
patch=(b/"🗑️generated/🧩️puzzle5d-catalog-borrow-scan.patch").read_text().splitlines();i=next(i for i,l in enumerate(patch) if l.startswith("+enum Puzzle5dCatalogMatch"))-1;ls=[]
while i<len(patch):
 l=patch[i]
 if l.startswith("+#[cfg(test)]"):break
 if l.startswith("+") and not l.startswith("+++"):ls.append(l[1:])
 i+=1
assert any("fn puzzle5d_compare_catalog_page" in x for x in ls)
f=json.loads(Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/➕️add-node-and-brush-part/🧪️tests/🔣️catalog-index.json").read_text());lit=lambda s:json.dumps(s,ensure_ascii=False)
tests=[]
for j,c in enumerate(f["cases"]):
 rows=",".join(lit(x) for x in c["rows"]);exp="None" if c["expected"] is None else "Some("+str(c["expected"])+")"
 tests.append(f"""#[test] fn case_{j}() {{ let rows:&[&str]=&[{rows}];let wanted={lit(c['wanted'])};let mut found=None;for (i,row) in rows.iter().enumerate(){{let mut off=0;loop{{match puzzle5d_compare_catalog_page(row,wanted,off,{c['page']}){{Puzzle5dCatalogMatch::Different=>break,Puzzle5dCatalogMatch::Continue(n)=>{{assert!(n>off);off=n}},Puzzle5dCatalogMatch::Equal=>{{found=Some(i);break}}}}}}if found.is_some(){{break}}}}assert_eq!(found,{exp});}}""")
source="\n".join(ls)+"\n"+"\n".join(tests);out=b/"🗑️generated/🧪️catalog-index-native";result=subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2024","--test","-o",str(out),"-"],input=source,text=True,capture_output=True);assert result.returncode==0,result.stderr;run=subprocess.run([str(out.resolve())],text=True,capture_output=True);print(run.stdout);assert run.returncode==0,run.stderr
