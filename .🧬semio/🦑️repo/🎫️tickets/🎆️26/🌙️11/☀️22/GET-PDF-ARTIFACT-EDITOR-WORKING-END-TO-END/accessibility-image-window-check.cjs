const f=require("fs"),p=require("path"),a=require("node:assert/strict"),cp=require("child_process"),{DatabaseSync}=require("node:sqlite");
const panel=f.readFileSync(p.join(process.argv[2],"🗂️panels/🦀️.rs"),"utf8"), root=__dirname, gen=p.join(root,"🗑️generated");
const match=panel.match(/^fn uncovered_image_section\([\s\S]+?\n\}/m);
const cases=JSON.parse(f.readFileSync(p.join(root,"accessibility-image-window-cases.json"),"utf8"));
const db=new DatabaseSync(":memory:");const pageRows=db.prepare("select key as id from json_each(?) where key>=? and key<? order by key");
const inputs=cases.map(({name,count,start,end,wanted})=>{a.deepEqual(pageRows.all(JSON.stringify(Array(count).fill(0)),start,end).map(row=>row.id),wanted,name);return "test("+[JSON.stringify(name),count,start,end,"&["+wanted.join(",")+"]"].join(",")+");";});db.close();
const rust=[
"#![allow(dead_code)]",
"pub type BuiltNode=Vec<(String,String)>;type UiAssemblyResult<T>=Result<T,()>;",
"mod semio_ui_contract { pub use super::BuiltNode; }",
"mod ui { pub struct Label(pub super::UiText); }",
"struct UiText;impl UiText{fn clipped(_: &str)->Self{Self}}",
"struct TreeWindows<'a>{start:usize,end:usize,tag:std::marker::PhantomData<&'a str>}",
"#[derive(Copy,Clone)] enum Locale{En,De} fn pick_label(locale:Locale,en:&'static str,de:&'static str)->&'static str{match locale{Locale::En=>en,Locale::De=>de}}",
"fn item(id:&str,title:&str,_:&str,_:&str,_:())->UiAssemblyResult<BuiltNode>{Ok(vec![(id.into(),title.into())])}",
"fn arguments(_: &[(&str,&str)],_: &[(&str,f64)])->UiAssemblyResult<()>{Ok(())}",
"fn tree_window_indexed_section(windows:&TreeWindows<'_>,_:&str,_:ui::Label,_:bool,total:usize,mut row:impl FnMut(usize)->UiAssemblyResult<BuiltNode>)->UiAssemblyResult<BuiltNode>{let mut out=Vec::new();for i in windows.start..windows.end.min(total){out.extend(row(i)?);}Ok(out)}",
...(match?[match[0]]:[
"fn uncovered_image_section(entries:&[(usize,usize)],_:&TreeWindows<'_>,_:&str,_:Locale)->UiAssemblyResult<BuiltNode>{",
"Ok(entries.iter().take(64).map(|(page,count)|(format!(\"pdf-accessibility-images-{page}\"),count.to_string())).collect())}",
]),
"fn test(name:&str,count:usize,start:usize,end:usize,expected:&[usize]){",
"let rows=(0..count).map(|n|(n,1)).collect::<Vec<_>>();let windows=TreeWindows{start,end,tag:std::marker::PhantomData};",
"let received=uncovered_image_section(&rows,&windows,\"pdf\",Locale::En).unwrap();",
"assert_eq!(received.iter().map(|(id,_)|id[\"pdf-accessibility-images-\".len()..].parse::<usize>().unwrap()).collect::<Vec<_>>(),expected,\"{name}\");",
...(match?["let german=uncovered_image_section(&rows,&windows,\"pdf\",Locale::De).unwrap();assert!(german.iter().all(|(_,text)|text.contains(\"Bilder\")));"]:[]),
"}",
"fn main(){",...inputs,"}"
].join("\n");
const file=p.join(gen,"accessibility-image-window-check.rs"),bin=file.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
f.writeFileSync(file,rust);
a.equal(cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",file,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(cp.spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(cases.length,"image review windows matched independent SQLite outputs");
