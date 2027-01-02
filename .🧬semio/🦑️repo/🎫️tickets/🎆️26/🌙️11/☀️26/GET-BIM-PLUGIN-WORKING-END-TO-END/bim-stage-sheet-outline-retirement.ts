import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),base=join(gen,"bim-sheet-outline-scan-stage"),out=join(gen,"bim-sheet-outline-retirement-stage"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),bytes=await readFile(join(base,"review.json"));if(sha(bytes)!=="f41104560a9be1def1c19487a7b8af758e9267c495802d77a2a2a82fe4d99f54")throw Error("scan review changed");const parent=JSON.parse(bytes.toString()),scan=parent.changes[0],rootBytes=await readFile(join(gen,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"));if(sha(rootBytes)!==parent.baseReviewSha256)throw Error("root review changed");const root=JSON.parse(rootBytes.toString()),retire=root.changes.find((v:{path:string})=>v.path.endsWith("🧵️gestures/🌳️outline-retirement/🦀️.rs"));if(!retire)throw Error("retirement source absent");let a=await readFile(join(base,scan.after),"utf8"),b=await readFile(join(gen,"sheet-objects",retire.after),"utf8");if(sha(a)!==scan.after||sha(b)!==retire.after)throw Error("source changed");const once=(text:string,needle:string,replacement:string)=>{const i=text.indexOf(needle);if(i<0||text.indexOf(needle,i+needle.length)>=0)throw Error("anchor "+needle);return text.slice(0,i)+replacement+text.slice(i+needle.length)};
a=once(a,'    pub fn cancel_page(&mut self) -> Option<Vec<String>> { self.cancelled = true; self.index.cancel_page() }','    pub fn begin_retirement(&mut self) { self.cancelled = true; }\n\n    /// 📦 Transfers original index and key only after cancellation.\n    pub fn into_retirement(self) -> Result<(K, OutlineIndexBuilder), Self> {\n        if !self.cancelled { return Err(self); }\n        let Self { key, index, .. } = self;\n        Ok((key, index))\n    }\n\n    /// ♻️ Returns one page after cancellation.\n    pub fn cancel_page(&mut self) -> Option<Vec<String>> { self.cancelled = true; self.index.cancel_page() }');
const nativeTest=`
    #[test]
    fn sheet_scan_retirement_handoff_retains_original_rows() {
        let scan = SheetOutlineScan::new(1u64, 1);
        let mut scan = match scan.into_retirement() { Err(scan) => scan, Ok(_) => panic!("active scan detached") };
        assert_eq!(scan.step_with(&1, 1, Some("a"), |_| true, |_| true), SheetOutlineStep::Progress);
        scan.begin_retirement();
        let (_, builder) = match scan.into_retirement() { Ok(value) => value, Err(_) => panic!("cancelled scan refused") };
        assert_eq!(builder.after(), Some("a"));
    }
`;
a=a.split("\n").map(line=>line.trimStart().startsWith("///")?line.replace(/\\u\{([0-9a-fA-F]+)\}/g,(_m,h)=>String.fromCodePoint(parseInt(h,16))).replace(/\\u([0-9a-fA-F]{4})/g,(_m,h)=>String.fromCodePoint(parseInt(h,16))):line).join("\n").replace("/// ♻️ Returns one page at a time after cancellation.\n    pub fn begin_retirement", "/// 🛑 Marks the scan unavailable before its retirement transfer.\n    pub fn begin_retirement");
let i=a.lastIndexOf("\n}");if(i<0)throw Error("scan tests missing");a=a.slice(0,i)+nativeTest+a.slice(i);
b=once(b,'use semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::{OutlineIndex, OutlineIndexBuilder};','use semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::{OutlineIndex, OutlineIndexBuilder, SheetOutlineScan};');
b=once(b,'    pub(super) fn retain_published(&mut self, outline: OutlineIndex) -> Result<(), OutlineIndex> {','    pub(super) fn retain_sheet(&mut self, scan: SheetOutlineScan<()>) -> Result<(), SheetOutlineScan<()>> {\n        if !self.is_empty() { return Err(scan); }\n        let (_, builder) = match scan.into_retirement() { Ok(value) => value, Err(scan) => return Err(scan) };\n        self.rows = OutlineRows::from_builder(builder).map(RetiredOutline::Unpublished);\n        Ok(())\n    }\n\n    pub(super) fn retain_published(&mut self, outline: OutlineIndex) -> Result<(), OutlineIndex> {');
const retireTest=`
    #[test]
    fn sheet_retirement_waits_for_the_occupied_paid_slot() {
        let mut retirement = OutlineRowsRetirement::default();
        let mut previous = OutlineIndexBuilder::default();
        assert!(matches!(previous.push(&(), "earlier", true, 64), OutlinePush::Accepted { .. }));
        assert!(retirement.retain(previous).is_ok());
        let mut snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot::default();
        let at = semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2 { x: 0.0, y: 0.0 };
        let viewport = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Viewport::standard("sheet", "view", at);
        snapshot.viewports.cold_insert("sheet-vp".into(), viewport);
        let mut scan = SheetOutlineScan::new((), 1);
        assert!(matches!(scan.step(&(), 1, Some("sheet-vp"), &snapshot, |_| true), semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::SheetOutlineStep::Progress));
        let mut scan = match retirement.retain_sheet(scan) { Err(scan) => scan, Ok(()) => panic!("occupied slot overwritten") };
        scan.begin_retirement();
        let scan = match retirement.retain_sheet(scan) { Err(scan) => scan, Ok(()) => panic!("occupied slot overwritten") };
        let mut wallet = semio_framework_value::AuthoringWallet::self_funded();
        assert!(retire(&mut retirement, &mut wallet) > 0);
        assert!(retirement.retain_sheet(scan).is_ok());
        assert!(!retirement.is_empty());
        assert!(retire(&mut retirement, &mut wallet) >= "sheet-vp".len());
        assert!(retirement.is_empty());
    }
`;
i=b.lastIndexOf("\n}");if(i<0)throw Error("retirement tests missing");b=b.slice(0,i)+retireTest+b.slice(i);await mkdir(out,{recursive:true});const changes=[];for(const [row,content] of [[scan,a],[retire,b]] as const){const after=sha(content);await writeFile(join(out,after),content);changes.push({path:row.path,before:row.after,after,source:"object",stage:"guest"})}const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes},null,2)+"\n";await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
