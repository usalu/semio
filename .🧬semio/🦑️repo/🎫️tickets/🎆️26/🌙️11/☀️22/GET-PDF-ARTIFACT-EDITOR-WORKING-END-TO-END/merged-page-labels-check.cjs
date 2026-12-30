const a=require("node:assert/strict"),f=require("node:fs"),p=require("node:path"),{spawnSync}=require("node:child_process");
const root=process.argv[2],page=root+"/✏️editor/🖼️page";
const carry=f.readFileSync(page+"/✍️authoring/🧳️carry/🦀️.rs","utf8");
const nav=f.readFileSync(root+"/🧬️schema/📸️snapshot/📐️model/🎯️navigation/🦀️.rs","utf8");
const functions=["label_of","merged_labels"].map(name=>carry.match(new RegExp("^fn "+name+"[\\s\\S]+?^}","m"))?.[0]);
a.ok(functions.every(Boolean));
const lens=nav.match(/^pub struct PdfPageLabels[\s\S]+?^impl[\s\S]+?^}/m)?.[0]??"";
const fallible=functions[1].includes("Result<");
const rows=JSON.parse(f.readFileSync(p.join(__dirname,"merged-page-labels-cases.json"),"utf8"));
const rs=n=>n===null?"None":"Some("+JSON.stringify(n)+")";
const style=s=>s===null?"None":"Some(PdfPageLabelStyle::"+(s==="D"?"Decimal":"RomanLower")+")";
const list=items=>"vec!["+items.map(x=>"PdfPageLabelRange {start_index:"+x[0]+", style:"+style(x[1])+",prefix:"+rs(x[2])+".map(str::to_owned),start:"+x[3]+"}").join(",")+"]";
const d=p.join(__dirname,"🗑️generated"),file=p.join(d,"merged-page-labels.rs"),exe=p.join(d,process.platform==="win32"?"merged-page-labels.exe":"merged-page-labels");
f.writeFileSync(file,`
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum PdfPageLabelStyle { Decimal, RomanLower }
#[derive(Clone,Debug,PartialEq,Eq)]
struct PdfPageLabelRange {start_index:u32,style:Option<PdfPageLabelStyle>,prefix:Option<String>,start:u32}
struct PdfSnapshot{pages:Vec<()>,page_labels:Vec<PdfPageLabelRange>}
struct Placement<'a>{picks:&'a[usize],start:usize,replacing:bool}
#[derive(Debug,PartialEq,Eq)]
enum PdfFault{PageLabelRange}
type Fault=PdfFault;
fn refuse(fault:PdfFault,_:&str)->Fault{fault}
${lens}
${functions.join("\n")}
fn verify(id:&str,pages:usize,start:usize,replacing:bool,picks:&[usize],target:Vec<PdfPageLabelRange>,source:Vec<PdfPageLabelRange>,expected:Option<Vec<PdfPageLabelRange>>) {
    let base=PdfSnapshot{pages:vec![();pages],page_labels:target};
    let source=PdfSnapshot{pages:Vec::new(),page_labels:source};
    let placement=Placement{picks,start,replacing};
    let actual=merged_labels(&base,&source,&placement)${fallible?".ok()":""};
    assert_eq!(${fallible?"actual":"Some(actual)"},expected,"{id}");
}
fn main(){
    ${rows.map(c=>"verify("+JSON.stringify(c.id)+","+[c.targetPages,c.start,c.replace].join(",")+",&"+JSON.stringify(c.picks)+","+list(c.target)+","+list(c.source)+","+(c.expected===null?"None":"Some("+list(c.expected)+")")+");").join("\n    ")}
    println!("${rows.length} exact merged page-label controls passed");
}
`);
for(const [command,args] of [["rustup",["run","nightly-2026-07-20","rustc","--edition=2021",file,"-Awarnings","-o",exe]],[exe,[]]]){
    const r=spawnSync(command,args,{stdio:"inherit"});if(r.status!==0)process.exit(r.status??1);
}
