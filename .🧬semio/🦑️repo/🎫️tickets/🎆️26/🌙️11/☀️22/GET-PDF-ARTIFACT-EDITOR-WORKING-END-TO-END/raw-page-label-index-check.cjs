const a=require("node:assert/strict"),f=require("node:fs"),p=require("node:path"),{spawnSync}=require("node:child_process");
const root=process.argv[2];
const names=["🔨️modules/⬇️lift/📚️catalog-and-page-mode/🦀️.rs","🔨️modules/⬇️lift/🧩️lifter-and-document/🧭️document-lift/🧭️controlled/🦀️.rs","🧬️schema/🔎️graph-projection/📚️catalog-and-page-mode/🦀️.rs"];
const inputs=names.map(n=>f.readFileSync(p.join(root,n),"utf8"));
const selection=[
    inputs[0].match(/for \(index, value\) in pairs \{[\s\S]+?(?=let label = self.lift_page_label)/)?.[0],
    inputs[1].match(/let PdfObject::Int\(index\) = key else[\s\S]+?(?=let labels =)/)?.[0],
    inputs[2].match(/for \(index, value\) in pairs \{[\s\S]+?(?=let label = self.source.deref)/)?.[0],
];
a.ok(selection.every(Boolean));
const old=inputs[0].match(/start_index: (index[^,]+),/)?.[1];
const routes=selection.map((s,i)=>{
    const source=s.match(/let Ok\(index\) = (u32::try_from\(index\)) else/)?.[1];
    if(source)return source+".ok()";
    const fallback=i===2?inputs[2].match(/start_index: (index[^,]+),/)?.[1]:old;
    a.ok(fallback);
    return "Some("+fallback+")";
});
const tests=JSON.parse(f.readFileSync(p.join(__dirname,"raw-page-label-index-cases.json"),"utf8"));
const file=p.join(__dirname,"🗑️generated","raw-page-label-index.rs");
const exe=p.join(__dirname,"🗑️generated",process.platform==="win32"?"raw-page-label-index.exe":"raw-page-label-index");
f.writeFileSync(file,`
fn main(){
   let routes:[fn(i64)->Option<u32>;3]=[${routes.map(x=>"|index| "+x).join(",")}];
   let cases:[(i64,Option<u32>);${tests.length}]=[${tests.map(c=>"("+c.raw+","+(c.expected===null?"None":"Some("+c.expected+")")+")").join(",")}];
   for (route,test) in routes.iter().enumerate(){for (raw,expected) in cases{assert_eq!(test(raw),expected,"route {route}, raw index {raw}");}}
   println!("${tests.length*3} raw page-label index vectors passed across three mounted routes");
}
`);
for(const [command,args] of [["rustup",["run","nightly-2026-07-20","rustc","--edition=2021",file,"-o",exe]],[exe,[]]]){
    const r=spawnSync(command,args,{stdio:"inherit"});if(r.status!==0)process.exit(r.status??1);
}
