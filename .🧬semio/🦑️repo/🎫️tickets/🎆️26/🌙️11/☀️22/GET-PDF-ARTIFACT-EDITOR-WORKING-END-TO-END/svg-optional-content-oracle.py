from pathlib import Path
import hashlib
import json
import sys
import tempfile
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DecodedStreamObject, DictionaryObject, NameObject, NumberObject, TextStringObject
import fitz

root=Path(__file__).parent
writer=PdfWriter()
page=writer.add_blank_page(220,180)
name=NameObject

def dict_of(**values):
    return DictionaryObject({name("/"+key): value for key,value in values.items()})

def marked(group, content):
    return f"/OC /{group} BDC\n{content}\nEMC"

def text(word,y):
    return f"BT /F1 10 Tf 8 {y} Td ({word}) Tj ET"

def stream(body, **meta):
    result=DecodedStreamObject()
    result.set_data(body.encode("ascii"))
    result.update(dict_of(**meta))
    return writer._add_object(result)

shown=writer._add_object(dict_of(Type=name("/OCG"),Name=TextStringObject("Shown")))
hidden=writer._add_object(dict_of(Type=name("/OCG"),Name=TextStringObject("Hidden")))
writer.root_object[name("/OCProperties")]=dict_of(
    OCGs=ArrayObject([shown,hidden]),
    D=dict_of(BaseState=name("/ON"),ON=ArrayObject([shown]),OFF=ArrayObject([hidden]),Order=ArrayObject([shown,hidden])),
)
font=writer._add_object(dict_of(Type=name("/Font"),Subtype=name("/Type1"),BaseFont=name("/Helvetica")))
props=dict_of(Show=shown,Hide=hidden)
fonts=dict_of(F1=font)
bounds=ArrayObject(list(map(NumberObject,[0,0,180,48])))
keep_form=stream(text("FORMPUBLIC",36)+"\n"+marked("Hide",text("FORMPRIVATE",21)),
    Type=name("/XObject"), Subtype=name("/Form"), BBox=bounds,Resources=dict_of(Font=fonts,Properties=props))
off_form=stream(text("XOBJECTPRIVATE",35),
    Type=name("/XObject"), Subtype=name("/Form"), BBox=bounds,Resources=dict_of(Font=fonts,Properties=props),OC=hidden)
page[name("/Resources")]=dict_of(Font=fonts,Properties=props,XObject=dict_of(FKeep=keep_form,FHidden=off_form))
page[name("/Contents")]=stream(text("PAGEPUBLIC",164)+"\n"+marked("Hide",text("PAGEPRIVATE",147))+
    "\n"+marked("Show",text("GROUppUBLIC",132))+
    "\nq 1 0 0 1 0 72 cm /FKeep Do Q\nq 1 0 0 1 0 15 cm /FHidden Do Q")
def write_and_check(path):
    with path.open("xb") as file:
        writer.write(file)
    raw=PdfReader(path,strict=True)
    words=set(raw.pages[0].extract_text().split())
    assert words=={"PAGEPUBLIC","PAGEPRIVATE","GROUppUBLIC","FORMPUBLIC","FORMPRIVATE","XOBJECTPRIVATE"},words
    with fitz.open(path) as visual:
        actual=set(visual[0].get_text().split())
        assert actual=={"PAGEPUBLIC","GROUppUBLIC","FORMPUBLIC"},actual
    return {"sha256":hashlib.sha256(path.read_bytes()).hexdigest(),"allWords":sorted(words),"visibleWords":sorted(actual)}

if len(sys.argv)==3 and sys.argv[1]=="fixture":
    output=Path(sys.argv[2]).resolve()
    assert output.is_relative_to((root/"🗑️generated").resolve()),output
    print(json.dumps(write_and_check(output),sort_keys=True))
elif len(sys.argv)==1:
    with tempfile.TemporaryDirectory(prefix="svg-layers-",dir=root/"🗑️generated") as d:
        write_and_check(Path(d)/"layers.pdf")
    print("pypdf authoring/text and MuPDF default layer visibility independently agree on the six-word source witness")
else:
    raise SystemExit("use svg-optional-content-oracle.py [fixture <new-generated-pdf>]")
