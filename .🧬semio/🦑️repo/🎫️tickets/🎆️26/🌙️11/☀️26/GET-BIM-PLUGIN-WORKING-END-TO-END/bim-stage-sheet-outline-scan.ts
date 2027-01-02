import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),out=join(gen,"bim-sheet-outline-scan-stage"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),bytes=await readFile(join(gen,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"));if(sha(bytes)!=="9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69")throw Error("base changed");const base=JSON.parse(bytes.toString()),row=base.changes.find((x:{path:string})=>x.path.endsWith("🕹️interaction/🌳️canvas-outline/🦀️.rs"));if(!row)throw Error("outline source missing");const before=await readFile(join(gen,"sheet-objects",row.after),"utf8");if(sha(before)!==row.after)throw Error("outline source changed");
const native=String.raw`
/// 🧮 Advances one ID-ordered Sheet viewport per caller-funded work step.
pub struct SheetOutlineScan<K: PartialEq> {
    key: K,
    total: usize,
    position: usize,
    index: OutlineIndexBuilder,
    cancelled: bool,
}

/// 🧭 Reports exact scan progress without publishing a partial total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetOutlineStep {
    Progress,
    Pending,
    Complete,
    Stale,
    Cancelled,
    Unavailable,
}

impl<K: PartialEq> SheetOutlineScan<K> {
    /// 🔑 Binds an ordinal cursor to the caller's exact immutable Sheet owner.
    pub fn new(key: K, total: usize) -> Self {
        Self { key, total, position: 0, index: OutlineIndexBuilder::default(), cancelled: false }
    }

    /// 📍 Identifies the next ordinal to read from the same immutable layout.
    pub fn position(&self) -> usize { self.position }

    /// 🧾 Admits at most one borrowed viewport identity after charging work.
    pub fn step(&mut self, key: &K, total: usize, id: Option<&str>, snapshot: &ModelSnapshot, charge: impl FnOnce(u64) -> bool) -> SheetOutlineStep {
        self.step_with(key, total, id, charge, |id| kind_holding(snapshot, id).is_some_and(|entity| !entity.library))
    }

    fn step_with(&mut self, key: &K, total: usize, id: Option<&str>, charge: impl FnOnce(u64) -> bool, included: impl FnOnce(&str) -> bool) -> SheetOutlineStep {
        if self.cancelled { return SheetOutlineStep::Cancelled; }
        if &self.key != key || self.total != total { return SheetOutlineStep::Stale; }
        if self.position == self.total { return SheetOutlineStep::Complete; }
        let Some(id) = id else { return SheetOutlineStep::Unavailable };
        let bytes = if id.len() > semio_framework::PUBLIC_INVOCATION_STRING_BYTES { 0 } else { self.index.after().map_or(0, str::len).saturating_add(id.len().saturating_mul(2)) };
        let work = 1u64.saturating_add(bytes.div_ceil(1024) as u64);
        if !charge(work) { return SheetOutlineStep::Pending; }
        if action_addressable(id) && included(id) && !matches!(self.index.push(&(), id, true, bytes), OutlinePush::Accepted { .. }) { return SheetOutlineStep::Unavailable; }
        self.position += 1;
        SheetOutlineStep::Progress
    }

    /// 📦 Publishes only after exact source exhaustion under the same owner.
    pub fn finish(self, key: &K, total: usize) -> Result<(OutlineIndex, Option<String>), Self> {
        if self.cancelled || &self.key != key || self.total != total || self.position != self.total { return Err(self); }
        let Self { key, total, position, index, cancelled } = self;
        match index.finish(&()) {
            Ok(value) => Ok(value),
            Err(index) => Err(Self { key, total, position, index, cancelled }),
        }
    }

    /// \u267B️ Returns one page at a time after cancellation.
    pub fn cancel_page(&mut self) -> Option<Vec<String>> { self.cancelled = true; self.index.cancel_page() }

    /// \u267B️ Returns the retained cursor after its pages are retired.
    pub fn cancel_cursor(&mut self) -> Option<String> { self.cancelled = true; self.index.cancel_cursor() }
}
`;
const tests=String.raw`
    #[test]
    fn sheet_scan_rejects_stale_unpaid_and_out_of_order() {
        let mut scan = SheetOutlineScan::new(1u64, 2);
        assert_eq!(scan.step_with(&2, 2, Some("a"), |_| true, |_| true), SheetOutlineStep::Stale);
        assert_eq!(scan.step_with(&1, 2, Some("a"), |_| false, |_| true), SheetOutlineStep::Pending);
        assert_eq!(scan.position(), 0);
        assert_eq!(scan.step_with(&1, 2, Some("b"), |_| true, |_| true), SheetOutlineStep::Progress);
        assert_eq!(scan.step_with(&1, 2, Some("a"), |_| true, |_| true), SheetOutlineStep::Unavailable);
        assert_eq!(scan.position(), 1);
        assert!(scan.finish(&1, 2).is_err());
    }

    #[test]
    fn sheet_scan_publishes_only_complete_sorted_rows() {
        let mut scan = SheetOutlineScan::new(1u64, 3);
        assert_eq!(scan.step_with(&1, 3, Some("a"), |_| true, |_| true), SheetOutlineStep::Progress);
        assert_eq!(scan.step_with(&1, 3, Some("b"), |_| true, |_| false), SheetOutlineStep::Progress);
        assert_eq!(scan.step_with(&1, 3, Some("c"), |_| true, |_| true), SheetOutlineStep::Progress);
        assert_eq!(scan.step_with(&1, 3, None, |_| true, |_| true), SheetOutlineStep::Complete);
        let (index, _) = match scan.finish(&1, 3) { Ok(value) => value, Err(_) => panic!("completed scan refused") };
        assert_eq!(index.total, 2);
        assert_eq!(index.pages.get(0).unwrap().as_slice(), ["a", "c"]);
    }

    #[test]
    fn sheet_scan_skips_invalid_ids_and_retires_pages() {
        let long = "z".repeat(semio_framework::PUBLIC_INVOCATION_STRING_BYTES + 1);
        let mut scan = SheetOutlineScan::new(7u64, 131);
        for n in 0..130 {
            let id = format!("vp-{n:03}");
            assert_eq!(scan.step_with(&7, 131, Some(&id), |_| true, |_| true), SheetOutlineStep::Progress);
        }
        assert_eq!(scan.step_with(&7, 131, Some(&long), |_| true, |_| panic!("oversized id classified")), SheetOutlineStep::Progress);
        assert_eq!(scan.position(), 131);
        assert_eq!(scan.cancel_page().unwrap().len(), 2);
        assert_eq!(scan.cancel_page().unwrap().len(), 64);
        assert_eq!(scan.cancel_page().unwrap().len(), 64);
        assert!(scan.cancel_page().is_none());
        assert!(scan.cancel_cursor().is_some());
        assert!(scan.finish(&7, 131).is_err());
    }
`;
const anchor="fn page_bounds(total: usize, offset: usize) -> Range<usize> {",i=before.indexOf(anchor),tail=before.lastIndexOf("\n}");if(i<0||before.indexOf(anchor,i+1)>=0||tail<0)throw Error("anchors changed");const intermediate=before.slice(0,i)+native+"\n"+before.slice(i),j=intermediate.lastIndexOf("\n}");const after=intermediate.slice(0,j)+tests+intermediate.slice(j);await mkdir(out,{recursive:true});const digest=sha(after);await writeFile(join(out,digest),after);const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes:[{path:row.path,before:row.after,after:digest,source:"object",stage:"guest"}]},null,2)+"\n";await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),after:digest}));
