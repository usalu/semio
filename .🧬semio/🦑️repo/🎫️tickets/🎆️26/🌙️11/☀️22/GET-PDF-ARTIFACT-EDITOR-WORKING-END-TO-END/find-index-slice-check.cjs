const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated");
const search=f.readFileSync(p.join(product,"🔭️view/🔍️search/🦀️.rs"),"utf8");
const index=f.readFileSync(p.join(product,"🗂️index/🦀️.rs"),"utf8");
const matcher=search.slice(search.indexOf("/// 📝 One searchable text run"),search.indexOf("/// 🖍️ One translucent layer"));
const indexTypes=index.slice(index.indexOf("pub const SEARCH_CHUNK_PAGES"),index.indexOf("/// 🎯️ The selected result"));
const progress=index.slice(index.indexOf("fn find_neighbor"),index.indexOf("/// 🧮️ Deterministic work"));
const pick=name=>index.match(new RegExp("^    (?:pub )?fn "+name+"\\([\\s\\S]+?\\n    \\}","m"))[0];
const rust=[
"#![allow(dead_code)]",
matcher,indexTypes,progress,
"#[derive(Clone, Copy, PartialEq, Eq,Debug)] enum ObjectKind { Text }",
"#[derive(Default)] struct ViewState { query:String, match_case:bool, active:Option<usize> }",
"#[derive(Default)] struct PdfSnapshot { pages:Vec<PdfPage> }",
"struct PdfPage; impl PdfPage { fn new(_:f64,_:f64)->Self { Self } }",
"struct PageSheet; impl PageSheet { fn of(_: &PdfSnapshot,_:&ViewState)->Self { Self } }",
"struct FontMeasurements<'a>(&'a PdfSnapshot); impl<'a> FontMeasurements<'a> { fn new(s: &'a PdfSnapshot)->Self { Self(s) } }",
"struct FindDestination;",
"fn count_work(_: u64, _:u64) {}",
"struct DocumentIndex { pages:Vec<Option<IndexedPage>>, search:Option<SearchScan> }",
"impl DocumentIndex {",
"fn new(s:&PdfSnapshot,_:&PageSheet)->Self { Self {pages:s.pages.iter().map(|_|None).collect(),search:None} }",
"fn page(&self,at:usize,_:&mut FontMeasurements)->Option<&IndexedPage> { self.pages.get(at)?.as_ref() }",
"fn find_destination(&self,_:usize)->Option<FindDestination> { panic!(\"no deferred navigation requested in this test\") }",
...["advance_measured","start_search","continue_search","advance_visible","known_results"].map(pick),
"}",
pick("long_find_resumes_inside_an_object_and_rejects_replayed_steps"),
"fn main(){long_find_resumes_inside_an_object_and_rejects_replayed_steps();}",
].join("\n");
const src=p.join(gen,"find-index-slice-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
f.writeFileSync(src,rust);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log("Mounted long-run index advance, continuation, stale replay and visible result tests passed with seeded placements.");
