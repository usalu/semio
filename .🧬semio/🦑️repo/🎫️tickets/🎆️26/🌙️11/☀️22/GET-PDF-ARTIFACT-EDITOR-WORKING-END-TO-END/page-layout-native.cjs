const fs = require("node:fs"), path = require("node:path"), cp = require("node:child_process");
const root = process.cwd();
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/";
const spread = fs.readFileSync(path.join(root, base, "🔭️view/📖️spread/🦀️.rs"), "utf8");
const geometry = fs.readFileSync(path.join(root, base, "🧭️geometry/🧭️coordinates/🦀️.rs"), "utf8");
const patch = fs.readFileSync(path.join(__dirname, "page-layout-candidate.patch"), "utf8");
const cut = (s, a, b) => { const i=s.indexOf(a), j=s.indexOf(b,i); if(i<0||j<=i) throw Error("missing extraction anchor: "+a); return s.slice(i,j); };
const updated = patch.slice(patch.indexOf("@@")).split("\n").slice(1).filter(line=>line.startsWith("+")||line.startsWith(" ")).map(line=>line.slice(1)).join("\n");
const viewport = cut(geometry,"#[derive(Clone, Copy)]","pub fn cubic(");
const layout = cut(spread,"#[derive(Clone, Copy, Debug, PartialEq, Eq)]","impl PageLayout");
const row = cut(spread,"pub fn row_of(","/// 📐️ The");
const oldRects = cut(spread,"pub fn page_rects(","/// 📄️ The viewport");
const newRects = cut(updated,"fn walk_placements(","/// 📄️ The viewport");
const oldStruct = cut(spread,"pub struct PageSheet {","impl PageSheet");
const newStruct = cut(updated,"pub struct PageSheet {","impl PageSheet");
const oldArrange = cut(spread,"    pub fn arranged(","    pub fn layout(");
const newArrange = cut(updated,"    pub fn arranged(","    pub fn layout(");
const oldHit = cut(spread,"    pub fn page_at(","    /// 📚️ The pages that share");
const newHit = cut(updated,"    pub fn page_at(","    /// 📚️ The pages that share");
const countedStruct = newStruct.replace("fn push(&mut self, [left, top, width, height]: [f64; 4], row_start: bool) {","fn push(&mut self, [left, top, width, height]: [f64; 4], row_start: bool) { CHECKS.fetch_add(1, Ordering::Relaxed);");
if(countedStruct===newStruct)throw Error("missing invariant counter anchor");
const corpus=JSON.parse(fs.readFileSync(path.join(root,base,"🧪️tests/🔬️unit/🧪️page-spread.json"),"utf8"));
const f=n=>Number.isInteger(n)?n+".0":String(n);
const cases=corpus.layouts.map((c,i)=>{
 const pages=c.pages.map(p=>`Page { media_box: [0.0,0.0,${f(p.size[0])},${f(p.size[1])}], crop_box: None, rotate: ${p.rotate||0}, user_unit: None }`).join(",");
 return `#[test] fn corpus_${i}() { compare(vec![${pages}], Layout {spread:${c.spread},cover:${c.cover}}); }`;
}).join("\n");
const tests=`
fn compare(pages: Vec<Page>, layout: Layout) {
    let snapshot = Snapshot { pages };
    SIZES.store(0, Ordering::Relaxed);
    let old = old::PageSheet::arranged(&snapshot, layout);
    let old_count = SIZES.load(Ordering::Relaxed);
    SIZES.store(0, Ordering::Relaxed); CHECKS.store(0, Ordering::Relaxed);
    let new = new::PageSheet::arranged(&snapshot, layout);
    let new_count = SIZES.load(Ordering::Relaxed);
    assert_eq!(old.viewports().len(), new.viewports().len());
    for (a,b) in old.viewports().iter().zip(new.viewports()) {
        for (x,y) in a.clip_rect().into_iter().zip(b.clip_rect()) { assert_eq!(x.to_bits(), y.to_bits(), "{x:?} vs {y:?}"); }
    }
    for (x,y) in [(0.0,0.0),(10.0,10.0),(200.0,300.0),(1.0,1e20),(f64::NAN,0.0),(f64::INFINITY,0.0)] {
        assert_eq!(old.page_at(x,y),new.page_at(x,y));
    }
    assert_eq!(old_count,snapshot.pages.len());
    assert_eq!(new_count,snapshot.pages.len());
    assert_eq!(CHECKS.load(Ordering::Relaxed),snapshot.pages.len());
    println!("COUNTS pages={} original_viewports={} candidate_viewports={} invariant_pushes={}", snapshot.pages.len(),old_count,new_count,CHECKS.load(Ordering::Relaxed));
}
${cases}
#[test] fn crop_unit_rotated_and_extreme() {
    let pages=vec![
        Page { media_box:[-0.0,0.0,200.0,300.0],crop_box:Some([20.0,30.0,180.0,270.0]),rotate:90,user_unit:Some(2.0) },
        Page { media_box:[0.0,0.0,400.0,200.0],crop_box:Some([0.0,0.0,300.0,150.0]),rotate:270,user_unit:Some(0.5) },
        Page { media_box:[0.0,0.0,1e20,1e20],crop_box:None,rotate:180,user_unit:None },
        Page { media_box:[0.0,0.0,f64::INFINITY,2.0],crop_box:None,rotate:0,user_unit:None },
        Page { media_box:[0.0,0.0,0.0,-0.0],crop_box:None,rotate:0,user_unit:Some(f64::NAN) },
    ];
    for layout in [Layout{spread:false,cover:false},Layout{spread:true,cover:false},Layout{spread:true,cover:true}] { compare(pages.clone(),layout); }
}
#[test] fn empty() { compare(vec![],Layout{spread:true,cover:true}); }
`;
const buildModule = (name,rects,st,arrange,hit) => `mod ${name} { use super::*; ${rects} ${st} impl PageSheet { ${arrange} ${hit} pub fn viewports(&self)->&[PageViewport]{&self.viewports} } }`;
const program=[
 "use std::ops::Range; use std::sync::atomic::{AtomicUsize,Ordering}; static SIZES:AtomicUsize=AtomicUsize::new(0); static CHECKS:AtomicUsize=AtomicUsize::new(0); const PAGE_GAP:f64=16.0;",
 viewport, layout.replace("pub struct PageLayout","pub struct Layout"), row.replaceAll("PageLayout","Layout"),
 "#[derive(Clone)] struct Page { media_box:[f64;4], crop_box:Option<[f64;4]>, rotate:i32, user_unit:Option<f64> } struct Snapshot { pages:Vec<Page> } type PdfSnapshot=Snapshot; fn unplaced_viewport(page:&Page)->PageViewport { SIZES.fetch_add(1,Ordering::Relaxed); PageViewport::new(page.media_box,page.crop_box,page.rotate,page.user_unit,0.0) }",
 buildModule("old",oldRects,oldStruct,oldArrange,oldHit),buildModule("new",newRects,countedStruct,newArrange,newHit),tests
].join("\n").replaceAll("PageLayout","Layout");
if (process.argv.includes("--check")) {
 const checked=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--crate-name","fixture","--edition=2021","--test","-Awarnings","-Zno-codegen","-"],{input:program,stdio:["pipe","inherit","inherit"]});
 if(checked.status!==0)throw Error("detached Rust source query failed");
 console.log("Pinned Rust type-checked the native layout differential without code generation");
 process.exit(0);
}
if(!process.argv.includes("--run")) { console.log("Extracted exact original/candidate placement, viewport and hit anchors; 7 corpus layouts plus crop/unit/rotation/extreme and empty test generated in memory."); process.exit(0); }
const dir=path.join(__dirname,"🗑️generated"), stem=path.join(dir,"page-layout-native"), binary=stem+(process.platform==="win32"?".exe":"");
fs.mkdirSync(dir,{recursive:true});
if(fs.existsSync(stem+".rs")||fs.existsSync(binary))throw Error("fixture outputs already exist");
try {
 fs.writeFileSync(stem+".rs",program,{flag:"wx"});
 const built=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021","--test","-Awarnings",stem+".rs","-o",binary],{stdio:"inherit"});
 if(built.status!==0)throw Error("native test compile failed");
 const run=cp.spawnSync(binary,["--nocapture","--test-threads=1"],{stdio:"inherit"});
 if(run.status!==0)throw Error("native differential failed");
} finally {for(const f of [stem+".rs",binary])if(fs.existsSync(f))fs.unlinkSync(f)}
