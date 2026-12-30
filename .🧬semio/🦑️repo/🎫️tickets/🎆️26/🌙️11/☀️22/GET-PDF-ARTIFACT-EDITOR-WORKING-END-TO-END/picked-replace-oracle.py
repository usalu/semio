"""📄 Verify picked-page replacement with two independent PDF readers."""
import hashlib,importlib.util,json,pathlib,sys
import pymupdf,pypdf
HERE=pathlib.Path(__file__).parent
spec=importlib.util.spec_from_file_location("pick_fixture",HERE/"pdf-typed-pick-bounds-oracle.py")
pick=importlib.util.module_from_spec(spec);spec.loader.exec_module(pick)
config=json.loads((HERE/"pdf-typed-pick-bounds-fixtures.json").read_text())
small=next(x for x in config["cases"] if x["name"]=="small")
def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def pages(path,expected):
 a=pypdf.PdfReader(path,strict=True);b=pymupdf.open(path);assert len(a.pages)==len(b)==2
 assert [p.extract_text().strip() for p in a.pages]==expected
 assert [p.get_text().strip() for p in b]==expected
 assert [tuple(round(float(x),2) for x in p.mediabox) for p in a.pages]==[(0,0,240,180)]*2
 assert [(p.rect.width,p.rect.height) for p in b]==[(240,180)]*2
 b.close();return {"pages":expected,"sha256":digest(path),"readers":["pymupdf","pypdf"]}
def fixture(folder):
 folder.mkdir(parents=True,exist_ok=True);source=folder/"small.pdf";pick.build(source,config,small);sourceproof=pick.inspect(source,config,small)
 doc=pymupdf.open()
 for word in ("TARGET ONE","TARGET TWO"):doc.new_page(width=240,height=180).insert_text((24,72),word)
 doc.save(folder/"target.pdf");doc.close()
 return {"source":sourceproof,"target":pages(folder/"target.pdf",["TARGET ONE","TARGET TWO"])}
if __name__=="__main__":
 command=sys.argv[1];p=pathlib.Path(sys.argv[2]);print(json.dumps(fixture(p) if command=="fixture" else pages(p,["PICKED TWO","TARGET TWO"])))
