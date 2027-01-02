import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"), parent=await readFile(join(gen,"bim-sheet-live-window-lender-stage/review.json"));if(sha(parent)!=="edd8ea69316379d2f2caf7f0351c17299eab6707225adc14a8879635044271b6")throw Error("parent changed");
const base=JSON.parse(await readFile(join(gen,"bim-candidate-source-1625.json"),"utf8"));const path="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🪟️surfaces/🦀️.rs",before=await readFile(join(base.root,path),"utf8");if(sha(before)!=="370360deea3be8a6312fbf846cd7de18b3b39e4792ed2e5f21ea1a7b6e9ec36e")throw Error("source changed");
const source=String.raw`
/// 🧮️ Detached freshness journal; no production caller is connected.
#[allow(dead_code)]
mod refresh_authority_journal {
    use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
    const REFRESH_AUTHORITY_ENABLED: bool = false;
    const DIRTY: u64 = 0;
    const ACTIVE: u64 = 1;
    const CLEAN: u64 = 2;
    const EXHAUSTED: u64 = 3;
    const MAX_GENERATION: u64 = u64::MAX >> 2;
    pub struct Token { journal: Arc<RefreshAuthorityJournal>, active: u64 }
    pub struct Lease { journal: Arc<RefreshAuthorityJournal>, value: u64 }
    pub struct RefreshAuthorityJournal(AtomicU64);
    impl RefreshAuthorityJournal {
        pub fn new() -> Self { Self(AtomicU64::new(DIRTY)) }
        pub fn begin(self: &Arc<Self>) -> Option<Token> {
            if !REFRESH_AUTHORITY_ENABLED { return None; }
            self.begin_checked()
        }
        fn begin_checked(self: &Arc<Self>) -> Option<Token> {
            loop {
                let old = self.0.load(Ordering::SeqCst);
                if old & 3 == ACTIVE || old & 3 == EXHAUSTED { return None; }
                let generation = old >> 2;
                let next = if generation == MAX_GENERATION { (generation << 2) | EXHAUSTED } else { ((generation + 1) << 2) | ACTIVE };
                if self.0.compare_exchange(old, next, Ordering::SeqCst, Ordering::SeqCst).is_ok() { return (next & 3 == ACTIVE).then(|| Token { journal: Arc::clone(self), active: next }); }
            }
        }
        pub fn lease(self: &Arc<Self>) -> Option<Lease> { let value = self.0.load(Ordering::SeqCst); (value & 3 == CLEAN).then(|| Lease { journal: Arc::clone(self), value }) }
        pub fn current(self: &Arc<Self>, lease: &Lease) -> bool { Arc::ptr_eq(self, &lease.journal) && self.0.load(Ordering::SeqCst) == lease.value }
    }
    impl Token {
        pub fn complete(&self) -> bool { self.settle(CLEAN) }
        pub fn cancel(&self) -> bool { self.settle(DIRTY) }
        fn settle(&self, state: u64) -> bool {
            self.journal.0.compare_exchange(self.active, (self.active & !3) | state, Ordering::SeqCst, Ordering::SeqCst).is_ok()
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn refresh_journal_cancellation_and_stale_completion() {
            let journal = Arc::new(RefreshAuthorityJournal::new());
            assert!(journal.lease().is_none());
            assert!(journal.begin().is_none());
            let first = journal.begin_checked().unwrap();
            assert!(journal.begin_checked().is_none());
            assert!(first.cancel());
            assert!(!first.complete());
            let second = journal.begin_checked().unwrap();
            assert!(!first.cancel());
            assert!(second.complete());
            let lease = journal.lease().unwrap();
            assert!(journal.current(&lease));
            let foreign = Arc::new(RefreshAuthorityJournal::new());
            let foreign_token = foreign.begin_checked().unwrap();
            assert!(foreign_token.complete());
            assert!(!foreign.current(&lease));
            let third = journal.begin_checked().unwrap();
            assert!(!journal.current(&lease));
            assert!(third.cancel());
            assert!(journal.lease().is_none());
        }
        #[test]
        fn refresh_journal_exhaustion_is_permanent() {
            let journal = Arc::new(RefreshAuthorityJournal(AtomicU64::new((MAX_GENERATION << 2) | CLEAN)));
            assert!(journal.begin_checked().is_none());
            assert!(journal.begin_checked().is_none());
            assert!(journal.lease().is_none());
        }
    }
}
`;
const after=sha(before+source),out=join(gen,"bim-sheet-roster-refresh-journal-stage");await mkdir(out,{recursive:true});await writeFile(join(out,after),before+source);const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(parent),changes:[{path,before:sha(before),after,source:"object",stage:"guest"}]});await writeFile(join(out,"review.json"),review);console.log(sha(review));
