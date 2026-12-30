const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated"), rows=JSON.parse(f.readFileSync(p.join(root,"marked-property-cases.json"),"utf8"));
const source=f.readFileSync(p.join(product,"🔭️view/♿️accessibility/🦀️.rs"),"utf8");
const native=source.slice(source.indexOf("/// 🔖️ The marked content"),source.indexOf("//#endregion"));
const batch=native.includes("pub struct MarkedContentProperties");
const direct=native.includes("pub fn visit_images");
const formReview = native.includes("let mut forms_skipped");
const formCases = JSON.parse(f.readFileSync(p.join(root,"form-image-review-cases.json"),"utf8"));
const panel=source.match(/^pub fn uncovered_images\([\s\S]+?\n\}/m)[0];
const db=new DatabaseSync(":memory:");
const resource=db.prepare("select json_extract(value,'$[1]') as entries from json_each(?) where json_extract(value,'$[0]') = ?");
const mcid=db.prepare("select case when count(*)=1 and json_type(value,'$[1]')='integer' and json_extract(value,'$[1]')>=0 then json_extract(value,'$[1]') end as id from json_each(?) where json_extract(value,'$[0]')='MCID'");
const literal=JSON.stringify;
const inputs=rows.map(({name,props,ops,at,expected})=>{
    const ref=at.toSorted((x,y)=>x-y).map(index=>{
        const stack=[];
        for(const [type,tag,value] of ops.slice(0,index)){
            if(type==="end"){stack.pop();continue;}
            if(!["begin","named","inline"].includes(type))continue;
            let entries="[]";
            if(type==="named"){const candidates=resource.all(literal(props),value);if(candidates.length===1)entries=candidates[0].entries;}
            if(type==="inline")entries=literal(value);
            stack.push(tag==="Artifact"?"artifact":mcid.get(entries).id?.toString()??"unmarked");
        }
        return stack.findLast(x=>x!=="unmarked")??"unmarked";
    });
    a.deepEqual(ref,expected,name);
    const dict=entries=>"vec!["+entries.map(([key,value])=>"PdfDictEntry{key:"+literal(key)+".into(),value:"+(
        Number.isInteger(value)?"PdfObject::Int("+value+")":"PdfObject::Name("+literal(value)+".into())")+"}").join(",")+"]";
    const records=props.map(([name,entries])=>"PdfNamedProperties{name:"+literal(name)+".into(),entries:"+dict(entries)+"}");
    const prog=ops.map(([type,tag,val])=>{
        if(type==="end")return "PdfOp::EndMarkedContent";
        if(type==="paint")return "PdfOp::InlineImage{image:()}";
        if(type==="point")return "PdfOp::Other";
        if(type==="begin")return "PdfOp::BeginMarkedContent{tag:"+literal(tag)+".into()}";
        return "PdfOp::BeginMarkedContentWithProperties{tag:"+literal(tag)+".into(),properties:"+(
            type==="named"?"PdfPropertyList::Named{name:"+literal(val)+".into()}":"PdfPropertyList::Inline{entries:"+dict(val)+"}")+"}";
    });
    const expectedVisits=direct ? expected.filter((_,index)=>index===0||at.toSorted((x,y)=>x-y)[index-1]!==at.toSorted((x,y)=>x-y)[index]) : expected;
    return "test("+literal(name)+",vec!["+records.join(",")+"],vec!["+prog.join(",")+"],&mut["+at.join(",")+"],&["+expectedVisits.map(literal).join(",")+"]);";
});
const formSql=db.prepare("SELECT count(*) AS found FROM json_each(?) p WHERE json_extract(p.value,'$[1]')=0 AND json_extract(p.value,'$[0]') IN (SELECT value FROM json_each(?))");
const formTests=formCases.map(c=>{
    a.equal(formSql.get(literal(c.paints),literal(c.forms)).found>0,c.expected,c.id);
    const entries=c.paints.flatMap(([id,artifact])=>[
        ...(artifact?['PdfOp::BeginMarkedContent{tag:"Artifact".into()}']:[]),
        'PdfOp::PaintXObject{name:'+literal(id)+'.into()}',
        ...(artifact?['PdfOp::EndMarkedContent']:[]),
    ]);
    const refs=c.forms.map(id=>'StubImage{id:'+literal(id)+'.into()}');
    return '{let s=PdfSnapshot{properties:vec![],pages:vec![],images:vec![],forms:vec!['+refs.join(",")+']};'+
       'let ops=vec!['+entries.join(",")+'];let prop=MarkedContentProperties::new(&s);'+
       'let got=prop.visit_images(&ops,|_|panic!("form is not a direct page image"));'+
       'assert_eq(' + (formReview?'got':'false')+','+c.expected+','+literal(c.id)+');}';
}).map(s=>s.replace("assert_eq(","assert_eq!("));
db.close();
const rust=[
"#![allow(dead_code)]",
...((direct) ? [`
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
struct MarkedAllocator;
static OBSERVE: AtomicBool = AtomicBool::new(false);
static LARGE_ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for MarkedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() >= 1024 && OBSERVE.load(Relaxed) { LARGE_ALLOCS.fetch_add(1,Relaxed); }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }
}
#[global_allocator]
static ALLOC: MarkedAllocator = MarkedAllocator;
fn transparent_nesting() {
    let count = 20_000;
    let snapshot = PdfSnapshot { properties: Vec::new(), pages: Vec::new(), images: Vec::new(), forms: Vec::new() };
    let mut program = Vec::new();
    program.push(PdfOp::BeginMarkedContent { tag: "Artifact".into() });
    for index in 0..count {
        program.push(PdfOp::BeginMarkedContent { tag: if index%2==0 {"Span"} else {"Artifact"}.into() });
    }
    program.push(PdfOp::InlineImage{image:()});
    for _ in 0..count { program.push(PdfOp::EndMarkedContent); }
    program.push(PdfOp::InlineImage{image:()});
    program.push(PdfOp::EndMarkedContent);
    program.push(PdfOp::InlineImage{image:()});
    let properties = MarkedContentProperties::new(&snapshot);
    let mut expected = [MarkedContent::Artifact, MarkedContent::Artifact, MarkedContent::Unmarked].into_iter();
    OBSERVE.store(true,Relaxed);
    properties.visit_images(&program,|actual|assert_eq!(Some(actual),expected.next()));
    OBSERVE.store(false,Relaxed);
    assert_eq!(expected.next(),None);
    assert_eq!(LARGE_ALLOCS.load(Relaxed),0,"deep identical or transparent mark scopes need no stack allocation proportional to depth");
    println!("{count} transparent and repeated scopes retained constant marker state");
}`] : []),
"pub struct PdfSnapshot{properties:Vec<PdfNamedProperties>,pages:Vec<PdfPage>,images:Vec<StubImage>,forms:Vec<StubImage>}",
"struct StubImage{id:String}",
"static RESOURCE_LOOKUPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);", 
"impl PdfSnapshot{fn image(&self,name:&str)->Option<&StubImage>{RESOURCE_LOOKUPS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);self.images.iter().find(|image|image.id==name)}}", 
"pub struct PdfNamedProperties{name:String,entries:Vec<PdfDictEntry>}",
"pub struct PdfDictEntry{key:String,value:PdfObject}",
"pub enum PdfObject{Int(i64),Name(String)}",
"pub enum PdfOp{BeginMarkedContent{tag:String},BeginMarkedContentWithProperties{tag:String,properties:PdfPropertyList},EndMarkedContent,InlineImage{image:()},PaintXObject{name:String},Other}",
"pub enum PdfPropertyList{Inline{entries:Vec<PdfDictEntry>},Named{name:String}}",
"pub struct PdfPage{content:Vec<PdfOp>,images:Vec<usize>}",
"pub trait PdfProgram {fn len(&self)->usize;fn iter(&self)->Box<dyn Iterator<Item=&PdfOp>+'_>;} ",
"impl PdfProgram for Vec<PdfOp>{fn len(&self)->usize {Vec::len(self)}fn iter(&self)->Box<dyn Iterator<Item=&PdfOp>+'_>{Box::new(self.as_slice().iter())}}",
native,
"fn test(name:&str,props:Vec<PdfNamedProperties>,ops:Vec<PdfOp>,at:&mut[usize],expected:&[&str]){let snapshot=PdfSnapshot{properties:props,pages:Vec::new(),images:Vec::new(),forms:Vec::new()};let page=PdfPage{content:ops,images:Vec::new()};let mut got=Vec::new();",
"let "+(batch?"":"mut ")+"check=|mark|got.push(match mark{MarkedContent::Identified(id)=>id.to_string(),MarkedContent::Artifact=>\"artifact\".into(),MarkedContent::Unmarked=>\"unmarked\".into()});",
...(batch?[direct?"let _=at;MarkedContentProperties::new(&snapshot).visit_images(&page.content,check);":"MarkedContentProperties::new(&snapshot).visit(&page.content,at,check);"]:["let _=snapshot;at.sort_unstable();for index in at{check(marked_content_at(&page,*index));}"]),
"assert_eq!(got,expected,\"{name}\");}",
...(batch?[
panel,
"pub struct Figure{page_marks:Vec<(usize,i64)>}",
"#[derive(PartialEq,Eq)] enum ObjectKind{Image}",
"struct PageObject{kind:ObjectKind,end:usize}",
"struct FontMeasurements; impl FontMeasurements{fn new(_: &PdfSnapshot)->Self{Self}}",
"fn page_objects(_: &PdfSnapshot,_:usize,page:&PdfPage,_:&mut FontMeasurements)->Vec<PageObject>{GEOMETRY.fetch_add(1,std::sync::atomic::Ordering::Relaxed);page.images.iter().map(|&end|PageObject{kind:ObjectKind::Image,end}).collect()}",
"static GEOMETRY: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);", 
"struct Counted { content:Vec<PdfOp>, visits:std::cell::Cell<usize> }",
"impl PdfProgram for Counted {fn len(&self)->usize{self.content.len()}fn iter(&self)->Box<dyn Iterator<Item=&PdfOp>+\x27_>{Box::new(self.content.as_slice().iter().inspect(|_|self.visits.set(self.visits.get()+1)))}}",
"fn covered_index(){let objects=|| PdfPage{content:vec![PdfOp::BeginMarkedContentWithProperties{tag:\"Figure\".into(),properties:PdfPropertyList::Named{name:\"P\".into()}},PdfOp::PaintXObject{name:\"image\".into()},PdfOp::EndMarkedContent,PdfOp::BeginMarkedContent{tag:\"Artifact\".into()},PdfOp::InlineImage{image:()},PdfOp::EndMarkedContent,PdfOp::PaintXObject{name:\"form\".into()},PdfOp::PaintXObject{name:\"missing\".into()}],images:vec![4,1]};",
"let snapshot=PdfSnapshot{properties:vec![PdfNamedProperties{name:\"P\".into(),entries:vec![PdfDictEntry{key:\"MCID\".into(),value:PdfObject::Int(7)}]}],pages:vec![objects(),objects()],images:vec![StubImage{id:\"image\".into()},StubImage{id:\"image\".into()}],forms:vec![StubImage{id:\"form\".into()}]};",
`assert_eq!(uncovered_images(&snapshot,&[Figure{page_marks:vec![(0,7)]}]),${formReview ? "(vec![(1,1)],true)" : "vec![(1,1)]"});assert_eq!(GEOMETRY.load(std::sync::atomic::Ordering::Relaxed),0,"a direct scan does not materialize page geometry");assert_eq!(RESOURCE_LOOKUPS.load(std::sync::atomic::Ordering::Relaxed),0,"direct scan indexes image names once");`,
direct?"let source=Counted{content:(0..20_001).map(|i|if i%5==1 {PdfOp::InlineImage{image:()}}else{PdfOp::Other}).collect(),visits:std::cell::Cell::new(0)};let end=20_001;let mut seen=0;":"let source=Counted{content:(0..20_001).map(|_|PdfOp::Other).collect(),visits:std::cell::Cell::new(0)};let mut targets=(1..20_001).step_by(5).rev().collect::<Vec<_>>();let end=*targets.first().unwrap();let mut seen=0;",
"MarkedContentProperties::new(&snapshot)."+(direct?"visit_images(&source,":"visit(&source,&mut targets,")+"|value|{assert_eq!(value,MarkedContent::Unmarked);seen+=1;});assert_eq!(seen,4000);assert_eq!(source.visits.get(),end);println!(\"visited {end} operators once for {seen} image positions\");}",
]:[]),
"fn main(){",...inputs,...formTests,...(batch?["covered_index();"]:[]),...(direct?["transparent_nesting();"]:[]),"}"
].join("\n");
const src=p.join(gen,"marked-property-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
f.writeFileSync(src,rust);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(rows.length,"exact Rust marked-content cases matched the independent SQLite property lookup and stack oracle.");
