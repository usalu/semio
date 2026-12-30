const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated"), rows=JSON.parse(f.readFileSync(p.join(root,"alt-text-path-cases.json"),"utf8"));
const source=f.readFileSync(p.join(product,"🔭️view/♿️accessibility/🏷️structure/🦀️.rs"),"utf8");
const native=["entry","name","replaced","with_alternative"].map(name=>source.match(new RegExp("^(?:pub )?fn "+name+"(?:<'a>)?\\([\\s\\S]+?\\n\\}","m"))[0]).join("\n");
const lit=JSON.stringify;
const encode=value=>{
    if(Number.isInteger(value))return "PdfObject::Int("+value+")";
    if(value.$name!==undefined)return "PdfObject::Name("+lit(value.$name)+".into())";
    if(value.$text!==undefined)return "PdfObject::Text("+lit(value.$text)+".into())";
    if(Array.isArray(value))return "PdfObject::Array(vec!["+value.map(encode).join(",")+"])";
    return "PdfObject::Dict(vec!["+Object.entries(value).map(([k,v])=>"PdfDictEntry::new("+lit(k)+","+encode(v)+")").join(",")+"])";
};
const values=value=> Number.isInteger(value)||value.$name!==undefined||value.$text!==undefined?1:1+(Array.isArray(value)?value:Object.values(value)).reduce((count,child)=>count+values(child),0);
const inputs=rows.map(({name,wraps=0,tree,path,alt})=>{
    for(let i=0;i<wraps;i++)tree={S:{$name:"Sect"},K:tree};
    let copy=structuredClone(tree),current=copy;
    for(const index of path){
        if(!current||Array.isArray(current)||!current.K){current=null;break;}
        current=Array.isArray(current.K)?current.K[index]:index===0?current.K:null;
    }
    if(!current?.S?.$name)copy=null;
    else if(alt){delete current.Alt;current.Alt={$text:alt};}
    else delete current.Alt;
    return "test("+[lit(name),encode(tree),"&["+path.join(",")+"]",lit(alt),copy?"Some("+encode(copy)+")":"None",values(tree)].join(",")+");";
});
const runtime=[
"#![allow(dead_code)]",
"use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};",
"static CLONES:AtomicUsize=AtomicUsize::new(0);",
"#[derive(Debug,PartialEq,Eq)] enum PdfObject{Int(i64),Name(String),Text(String),Array(Vec<PdfObject>),Dict(Vec<PdfDictEntry>)}",
"#[derive(Clone,Debug,PartialEq,Eq)] struct PdfDictEntry{key:String,value:PdfObject}",
"#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ObjRef(u32,u32); pub struct ElementKey{object:ObjRef,path:Vec<usize>} pub struct PdfSnapshot{objects:Vec<PdfIndirectObject>} pub struct PdfIndirectObject{id:ObjRef,value:PdfObject}",
"impl PdfDictEntry{fn new(key:&str,value:PdfObject)->Self{Self{key:key.into(),value}}}",
"impl Clone for PdfObject{fn clone(&self)->Self{CLONES.fetch_add(1,Relaxed);match self{Self::Int(n)=>Self::Int(*n),Self::Name(n)=>Self::Name(n.clone()),Self::Text(n)=>Self::Text(n.clone()),Self::Array(n)=>Self::Array(n.clone()),Self::Dict(n)=>Self::Dict(n.clone())}}}",
native,
"fn test(name:&str,tree:PdfObject,path:&[usize],alt:&str,expected:Option<PdfObject>,maximum:usize){CLONES.store(0,Relaxed);let result=replaced(&tree,path,alt);let copied=CLONES.load(Relaxed);",
"assert_eq!(result,expected,\"{name}\");assert!(copied<=maximum,\"{name}: cloned {copied} values, maximum {maximum}\");println!(\"{name}: {copied} object-value clones, bound {maximum}\");}",
"fn owned() {\n    let key=ElementKey{object:ObjRef(3,0),path:Vec::new()};\n    let figure=||PdfObject::Dict(vec![PdfDictEntry::new(\"S\",PdfObject::Name(\"Figure\".into()))]);\n    let mut snapshot=PdfSnapshot{objects:vec![PdfIndirectObject{id:key.object,value:figure()},PdfIndirectObject{id:ObjRef(3,1),value:figure()}]};\n    let (reference,edited)=with_alternative(&snapshot,&key,\"new\").unwrap();\n    assert_eq!(reference,key.object);\n    assert_ne!(edited,snapshot.objects[0].value);\n    assert_eq!(snapshot.objects[0].value,figure());\n    snapshot.objects.push(PdfIndirectObject{id:key.object,value:figure()});\n    CLONES.store(0,Relaxed);\n    assert!(with_alternative(&snapshot,&key,\"new\").is_none());\n    assert_eq!(CLONES.load(Relaxed),0);\n}",
"fn main(){",...inputs,"owned();","}"
].join("\n");
const src=p.join(gen,"alt-text-path-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(rows.length,"exact Rust edit cases matched independent JavaScript structuredClone and bounded object copies.");
