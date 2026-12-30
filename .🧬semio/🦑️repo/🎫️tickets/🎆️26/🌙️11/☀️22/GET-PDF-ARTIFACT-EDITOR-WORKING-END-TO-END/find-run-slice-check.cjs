const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated"), rows=JSON.parse(f.readFileSync(p.join(root,"find-run-slice-cases.json"),"utf8"));
const source=f.readFileSync(p.join(product,"🔭️view/🔍️search/🦀️.rs"),"utf8");
const native=source.slice(source.indexOf("/// 📝 One searchable text run"),source.indexOf("/// ⏭️ The hit after"));
const resumed=native.includes("pub fn extend_run_hits");
const literal=JSON.stringify;
const inputs=rows.map(({name,query,matchCase,text,padding=0,following="",budget})=>{
    const value="x".repeat(padding)+text, fold=scalar=>Array.from(matchCase?scalar:scalar.toLowerCase());
    const needle=Array.from(query).flatMap(fold);
    const folded=[], begins=new Map(), ends=new Map();
    for(const [index,scalar] of Array.from(value).entries()){begins.set(folded.length,index);folded.push(...fold(scalar));ends.set(folded.length,index+1);}
    const expected=Array.from(begins.keys()).filter(offset=>ends.has(offset+needle.length)&&needle.every((part,i)=>folded[offset+i]===part))
        .map(offset=>[offset,Math.floor((ends.get(offset+needle.length)-1)/budget)]);
    return "test("+[literal(name),literal(query),matchCase,literal(text),padding,literal(following),budget,
        Math.ceil(Array.from(value).length/budget)||1,"&["+expected.map(([offset,tick])=>"("+offset+","+tick+")").join(",")+"]"].join(",")+");";
});
const runtime=[
"#![allow(dead_code)]",
native,
"fn test(name:&str,query:&str,match_case:bool,text:&str,padding:usize,following:&str,budget:usize,expected_steps:usize,expected:&[(usize,usize)]){",
"let text=\"x\".repeat(padding)+text; let mut pattern=FindPattern::new(query,match_case).unwrap(); let mut hits=Vec::new(); let mut observed=Vec::new(); let mut steps=0;",
...(resumed?[
"let mut cursor=FindRunCursor::default(); let mut no_grant=0; let initial=pattern.extend_run_hits(4,\"a\",&text,&mut cursor,&mut no_grant,&mut hits); assert_eq!(initial,text.is_empty(),\"zero work: {name}\");assert!(hits.is_empty());",
"loop {let mut remaining=budget;let start=hits.len();let done=pattern.extend_run_hits(4,\"a\",&text,&mut cursor,&mut remaining,&mut hits);",
"observed.extend(hits[start..].iter().map(|hit|(hit.offset,steps))); steps+=1; assert!(steps<=expected_steps,\"did not finish: {name}\");",
"if done {break;} assert_eq!(remaining,0,\"unused work: {name}\");}",
"if !following.is_empty(){let mut cursor=FindRunCursor::default();let mut remaining=budget;let mut after=Vec::new();assert!(pattern.extend_run_hits(4,\"b\",following,&mut cursor,&mut remaining,&mut after));assert!(after.is_empty());}"
]:["let _=(budget,following);pattern.extend_page_hits(4,[(\"a\",text.as_str())],&mut hits);steps+=1;observed.extend(hits.iter().map(|hit|(hit.offset,0)));"]),
"assert_eq!(steps,expected_steps,\"bounded turns: {name}\");assert_eq!(&observed,expected,\"scalar matches and first available turn: {name}\");",
"assert!(hits.iter().all(|hit|hit.page==4&&&*hit.object==\"a\"));assert!(hits.windows(2).all(|pair|std::sync::Arc::ptr_eq(&pair[0].object,&pair[1].object)));",
"let mut full=Vec::new();pattern.extend_page_hits(4,[(\"a\",text.as_str())],&mut full);assert_eq!(hits,full,\"synchronous parity: {name}\"); println!(\"{steps} turn(s), {} match(es): {name}\",hits.len());}",
"fn interleaved(){ let mut matcher=FindPattern::new(\"aba\",true).unwrap();let [mut left,mut right]=[FindRunCursor::default(),FindRunCursor::default()];let mut left_hits=Vec::new();let mut right_hits=Vec::new();assert!(!matcher.extend_run_hits(1,\"left\",\"xaba\",&mut left,&mut 3,&mut left_hits));assert!(!matcher.extend_run_hits(2,\"right\",\"abaz\",&mut right,&mut 1,&mut right_hits));assert!(matcher.extend_run_hits(1,\"left\",\"xaba\",&mut left,&mut 1,&mut left_hits));assert!(matcher.extend_run_hits(2,\"right\",\"abaz\",&mut right,&mut 3,&mut right_hits));assert_eq!(left_hits[0].offset,1);assert_eq!(right_hits[0].offset,0); assert!(!std::sync::Arc::ptr_eq(&left_hits[0].object,&right_hits[0].object));}",
"fn main(){",...inputs,"interleaved();","}"
].join("\n");
const src=p.join(gen,"find-run-slice-check.rs"), bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(rows.length,"cursor cases matched independent JavaScript scalar search");
