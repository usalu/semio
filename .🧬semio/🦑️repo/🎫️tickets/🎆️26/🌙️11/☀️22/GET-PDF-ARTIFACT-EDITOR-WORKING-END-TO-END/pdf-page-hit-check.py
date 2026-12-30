from pathlib import Path
import json,sqlite3,subprocess,sys,tempfile
import fitz

ticket=Path(__file__).parent
repo=Path.cwd()
coordinates=(repo/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️geometry/🧭️coordinates/🦀️.rs").read_text()
spread=(repo/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/📖️spread/🦀️.rs").read_text()
def extract(text,kind,name):
    start=text.index(kind+" "+name)
    op=text.index("{",start);depth=0
    for i in range(op,len(text)):
        if text[i]=="{":depth+=1
        if text[i]=="}":
            depth-=1
            if depth==0:return text[start:i+1]
    raise AssertionError(name)
sample=fitz.open()
for index in range(121):
    w=180+(index*97)%840;h=240+(index*71)%900
    p=sample.new_page(width=w,height=h)
    p.insert_text((20,30),"Page "+str(index+1))
    p.set_rotation((index%4)*90)
pdf=ticket/"🗑️generated"/"navigation-hit-fixture.pdf"
sample.save(pdf);sample.close()
source=fitz.open(pdf)
lines=[]
for p in source:
    box=p.mediabox;w,h=box.width,box.height;rot=p.rotation
    expected=(h,w) if rot in (90,270) else (w,h)
    assert (p.rect.width,p.rect.height)==expected
    lines.append(f"{w} {h} {rot}")
driver=(ticket/"pdf-page-hit-driver.rs").read_text()
assert sys.argv[1:] in ([],["--mounted"])
mounted=sys.argv[1:]==["--mounted"]
baseline=extract((ticket/"pdf-page-hit-baseline.rs").read_text(),"fn","page_at(")
candidate=(ticket/"pdf-page-hit-indexed.rs").read_text().strip()
live=extract(spread,"fn","page_at(")
if mounted:
    indexed=live.replace("fn page_at(","fn page_at_indexed(",1)
    assert "".join(indexed.split())=="".join(candidate.split()),"live method differs from reviewed candidate"
else:
    indexed=candidate
print("Verification mode:","mounted live page_at" if mounted else "ticket candidate")
substitutions={
 "__VIEWPORT__":"#[derive(Clone,Copy)] "+extract(coordinates,"struct","PageViewport"),
 "__VIEWPORT_NEW__":extract(coordinates,"fn","new("),
 "__VIEWPORT_AT__":extract(coordinates,"fn","at("),
 "__VIEWPORT_CLIP__":extract(coordinates,"fn","clip_rect("),
 "__VIEWPORT_CONTAINS__":extract(coordinates,"fn","contains("),
 "__VISIBLE_BOX__":extract(coordinates,"fn","visible_page_box("),
 "__ROW_OF__":extract(spread,"fn","row_of("),
 "__PAGE_RECTS__":extract(spread,"fn","page_rects("),
 "__UNPLACED__":extract(spread,"fn","unplaced_viewport("),
 "__SHEET__":"#[derive(Clone)] "+extract(spread,"struct","PageSheet"),
 "__ARRANGED__":extract(spread,"fn","arranged("),
 "__BASELINE__":baseline,
 "__INDEXED__":indexed,
}
for k,v in substitutions.items():
    assert driver.count(k)==1,k
    driver=driver.replace(k,v)
with tempfile.TemporaryDirectory(prefix="page-hit-",dir=ticket/"🗑️generated") as d:
    work=Path(d);rs=work/"hit.rs";rs.write_text(driver);fixture=work/"pages.txt";fixture.write_text("\n".join(lines)+"\n")
    edge=json.loads((ticket/"pdf-page-hit-cases.json").read_text())
    edge_file=work/"edge.txt";edge_file.write_text(" ".join(map(str,edge["point"]+[edge["expectedIndex"]]))+"\n"+"\n".join(" ".join(map(str,p)) for p in edge["pages"])+"\n")
    compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-A","warnings"]
    subprocess.run(compiler+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata",str(rs),"-o",str(work/"hit.rmeta")],check=True)
    exe=work/("hit.exe" if sys.platform=="win32" else "hit")
    subprocess.run(compiler+["-C","opt-level=3",str(rs),"-o",str(exe)],check=True)
    result=subprocess.run([str(exe),str(fixture),str(edge_file)],capture_output=True,text=True,check=True)
    db=sqlite3.connect(":memory:")
    db.execute("CREATE TABLE rects(layout INTEGER, idx INTEGER, l REAL, t REAL, w REAL, h REAL)")
    rows=[];queries=[]
    for line in result.stdout.splitlines():
        p=line.split()
        if p[0]=="R":rows.append((int(p[1]),int(p[2]),*map(float,p[3:])))
        elif p[0]=="Q":queries.append((int(p[1]),float(p[2]),float(p[3]),int(p[4])))
        else:raise AssertionError(line)
    db.executemany("INSERT INTO rects VALUES(?,?,?,?,?,?)",rows)
    for layout,x,y,actual in queries:
        found=db.execute("SELECT idx FROM rects WHERE layout=? AND w>0 AND h>0 AND ?>=l AND ?<=l+w AND ?>=t AND ?<=t+h ORDER BY idx LIMIT 1",(layout,x,x,y,y)).fetchone()
        expected=-1 if found is None else found[0]
        assert actual==expected,(layout,x,y,actual,expected)
    top=0.0
    for i,(w,h) in enumerate(edge["pages"]):
        db.execute("INSERT INTO rects VALUES(?,?,?,?,?,?)",(4,i,0.0,top,w,h));top+=max(0.0,h)+16.0
    x,y=edge["point"]
    hit=db.execute("SELECT idx FROM rects WHERE layout=4 AND w>0 AND h>0 AND ?>=l AND ?<=l+w AND ?>=t AND ?<=t+h ORDER BY idx LIMIT 1",(x,x,y,y)).fetchone()
    assert hit is not None and hit[0]==edge["expectedIndex"]
    print(f"MuPDF fixture pages={len(source)}; SQLite rectangle oracle queries={len(queries)} plus rounded-gap edge")
    print(result.stderr,end="")
    wasm=driver
    for old,new in [
        ("std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap()","include_str!("+json.dumps(str(fixture.resolve()),ensure_ascii=False)+").to_string()"),
        ("std::fs::read_to_string(std::env::args_os().nth(2).unwrap()).unwrap()","include_str!("+json.dumps(str(edge_file.resolve()),ensure_ascii=False)+").to_string()"),
        (" let large=PdfSnapshot{pages:"," if cfg!(target_os=\"wasi\"){eprintln!(\"wasi-cases={tested}\");return;}\n let large=PdfSnapshot{pages:")
    ]:
        assert wasm.count(old)==1,old
        wasm=wasm.replace(old,new)
    wasi=work/"wasi.rs";wasi.write_text(wasm);component=work/"hit.wasm"
    subprocess.run(compiler+["--target","wasm32-wasip2","-C","opt-level=3",str(wasi),"-o",str(component)],check=True)
    jco=Path("node_modules/@bytecodealliance/jco/dist/jco.js");assert jco.exists()
    wasi_result=subprocess.run(["node",str(jco),"run",str(component),"--jco-dir",str(work/"jco")],capture_output=True,text=True,timeout=90,check=True)
    assert "wasi-cases=37472" in wasi_result.stderr
    wasi_rows=[];wasi_queries=[]
    for line in wasi_result.stdout.splitlines():
        p=line.split()
        if p[0]=="R":wasi_rows.append((int(p[1]),int(p[2]),*map(float,p[3:])))
        elif p[0]=="Q":wasi_queries.append((int(p[1]),float(p[2]),float(p[3]),int(p[4])))
        else:raise AssertionError(line)
    assert wasi_rows==rows
    for layout,x,y,actual in wasi_queries:
        found=db.execute("SELECT idx FROM rects WHERE layout=? AND w>0 AND h>0 AND ?>=l AND ?<=l+w AND ?>=t AND ?<=t+h ORDER BY idx LIMIT 1",(layout,x,x,y,y)).fetchone()
        assert actual==(-1 if found is None else found[0])
    assert len(wasi_queries)==len(queries)
    print(f"WASI component via Jco: baseline vs indexed 37472 cases; SQLite queries={len(wasi_queries)}")
