import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

/** 🧪️ Check or apply the small Source-free-stock preflight after the frozen build is staged. */
const mode = process.argv[2];
if (mode !== "--check" && mode !== "--apply") throw new Error("Use --check or --apply");
const root = process.cwd();
const ticket = import.meta.dir;
const context = join(root, "🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs");
const hydration = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️mutation/🦀️.rs");
const tests = join(root, "🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🧪️tests/🦀️.rs");
const fixture = join(dirname(tests), "🧫️fixtures", "optional-source.tsv");
const ticketFixture = join(ticket, "history-optional-source.tsv");
for (const path of [context, hydration, tests, fixture]) if (path.length > 256) throw new Error(`Path exceeds 256 characters: ${path}`);
const files = new Map([context, hydration, tests].map(path => [path, readFileSync(path, "utf8")]));
if (existsSync(fixture)) throw new Error(`Fixture already exists: ${fixture}`);
function patch(path: string, anchor: string, replacement: string) {
  const text = files.get(path)!;
  const count = text.split(anchor).length - 1;
  if (count !== 1) throw new Error(`Expected one anchor, found ${count}: ${path}`);
  files.set(path, text.replace(anchor, replacement));
}
const contextAnchor = "    /// 🎯️ Offers Source-adaptive Work while requiring the whole physical receiving quantum.";
const contextCode = `
fn optional_receiving_free_funds(free:RetainedCloneGrant,work:u64,quote:RetainedCloneGrant,minimum_work:u64,head:(usize,usize,u64))->bool{
 quote.maximum_items.checked_add(head.0).is_some_and(|n|n<=free.maximum_items)
  &&quote.maximum_copy_bytes.checked_add(head.1).is_some_and(|n|n<=free.maximum_copy_bytes)
  &&quote.maximum_capacity_bytes<=free.maximum_capacity_bytes&&quote.maximum_release_bytes<=free.maximum_release_bytes
  &&quote.maximum_depth<=free.maximum_depth&&minimum_work.checked_add(head.2).is_some_and(|n|n<=work)
}
`;
const implAnchor = "impl<'a> StepContext<'a> {";
const contextText = files.get(context)!;
const implCount = contextText.split(implAnchor).length - 1;
if (implCount !== 1) throw new Error(`Expected one exact StepContext impl anchor, found ${implCount}`);
patch(context, implAnchor, contextCode + "\n" + implAnchor);
const method = `    /// 🪙️ Whether currently free Source stock funds an optional exact batch and its first scope.
    pub fn optional_native_receiving_funded(&self,quote:RetainedCloneGrant,minimum_work:u64)->Result<bool,ValueError>{
        let Some(budget)=self.return_budget.as_ref().filter(|budget|budget.get().is_bound()&&budget.get().table().is_some())else{return Ok(false)};
        let(free,work)=budget.get().remaining()?;
        Ok(optional_receiving_free_funds(free,work,quote,minimum_work,semio_framework_job_context_ledger::quota::original_receiving_scope_headroom()))
    }
`;
patch(context, contextAnchor, method + contextAnchor);
const hydrationAnchor = `    if funded{
     let mut scope=None;
     let result=cx.with_native_receiving_adaptive_exact_work`;
const hydrationReplacement = `    let source_funded=if funded{match cx.optional_native_receiving_funded(quote.0,2){
     Ok(ready)=>ready,
     Err(error)=>{*self.original_context_failure=Some(error.into());return false},
    }}else{false};
    if source_funded{
     let mut scope=None;
     let result=cx.with_native_receiving_adaptive_exact_work`;
patch(hydration, hydrationAnchor, hydrationReplacement);
const testAnchor = "#[test]\nfn scope_refusal_preserves_original_source_and_observation_causes(){";
const test = `#[test]
fn optional_source_batch_uses_free_stock_and_checked_headroom(){
 let quote=G{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:128,maximum_release_bytes:32,maximum_depth:1};
 for row in include_str!("🧫️fixtures/optional-source.tsv").lines().skip(1){
  let fields:Vec<_>=row.split(char::from(9)).collect();
  let n:Vec<u64>=fields[1..].iter().map(|value|value.parse().unwrap()).collect();
  let free=G{maximum_items:n[0] as usize,maximum_copy_bytes:n[1] as usize,maximum_capacity_bytes:n[2] as usize,maximum_release_bytes:n[3] as usize,maximum_depth:n[4] as usize};
  assert_eq!(super::super::optional_receiving_free_funds(free,n[5],quote,2,(20,1000,8)),n[6]==1,"{}",fields[0]);
 }
 let mut overflow=quote;overflow.maximum_copy_bytes=usize::MAX;
 assert!(!super::super::optional_receiving_free_funds(G{maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX},u64::MAX,overflow,2,(20,1000,8)));
}

`;
patch(tests, testAnchor, test + testAnchor);
const fixtureBytes = readFileSync(ticketFixture);
if (mode === "--apply") {
  for (const [path, text] of files) writeFileSync(path, text);
  writeFileSync(fixture, fixtureBytes);
}
console.log(JSON.stringify({ mode, files: [...files.keys()].map(path => resolve(path)), fixture, vectors: fixtureBytes.toString("utf8").trim().split("\n").length - 1 }));
