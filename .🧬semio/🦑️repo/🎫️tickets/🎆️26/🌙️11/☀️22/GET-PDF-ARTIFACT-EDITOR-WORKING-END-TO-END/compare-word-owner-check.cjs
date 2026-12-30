const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, pdf=process.argv[2];
const diff=f.readFileSync(p.join(pdf,"🔭️view/🆚️compare/🧮️diff/🦀️.rs"),"utf8").split("#[cfg(test)]")[0];
const source=f.readFileSync(p.join(pdf,"🆚️compare/🦀️.rs"),"utf8").match(/pub fn page_words\([\s\S]+?\n\}/)[0];
const rows=JSON.parse(f.readFileSync(p.join(root,"compare-word-owner-cases.json"),"utf8"));
const db=new DatabaseSync(":memory:");db.exec("create table sources (i integer primary key, kind text, id text, body text)");const insert=db.prepare("insert into sources values (?,?,?,?)");
rows.forEach((row,i)=>insert.run(i,row.kind,row.id,row.text));
const expected=db.prepare("select id, body from sources where kind='text' order by i").all().flatMap(({id,body})=>[...body.matchAll(/[^\p{White_Space}]+/gu)].map(match=>[match[0],id]));
db.close();
const lit=JSON.stringify;
const runtime=[diff,source,
"#[derive(Clone,Copy,PartialEq,Eq)]enum ObjectKind{Text,Image}",
"#[derive(Clone)]struct Object{id:String,text:String,kind:ObjectKind} struct PdfSnapshot{pages:Vec<Vec<Object>>} struct FontMeasurements<'a>(std::marker::PhantomData<&'a ()>);",
"fn page_objects(_: &PdfSnapshot,_:usize,shown:&[Object],_:&mut FontMeasurements<'_>)->Vec<Object>{shown.to_vec()}",
"fn main(){ let owner=PdfSnapshot{pages:vec![vec!["+rows.map(x=>"Object{id:"+lit(x.id)+".into(),text:"+lit(x.text)+".into(),kind:ObjectKind::"+(x.kind==="text"?"Text":"Image")+"}").join(",")+"]]};",
"let mut metrics=FontMeasurements(std::marker::PhantomData);let words=page_words(&owner,0,&mut metrics);assert!(page_words(&owner,1,&mut metrics).is_empty());",
"assert_eq!(words.iter().map(|w|(w.text.as_str(),w.object.as_ref())).collect::<Vec<(&str,&str)>>(),&["+expected.map(([w,id])=>"("+lit(w)+","+lit(id)+")").join(",")+"]);",
"for group in words.chunk_by(|x,y| x.object==y.object){for word in group {assert_eq!(word.object.as_ptr(),group[0].object.as_ptr(),\"one allocation per object\");}}",
"assert_ne!(words[0].object.as_ptr(),words[4].object.as_ptr());drop(owner);assert_eq!(&*words[0].object,\"aα\");",
"assert_eq!(marked(&words),[\"aα\",\"bβ\",\"c\"]);}",
].join("\n");
const src=p.join(root,"🗑️generated","compare-word-owner-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(expected.length,"words, stable source object custody and distinct report anchors matched");
