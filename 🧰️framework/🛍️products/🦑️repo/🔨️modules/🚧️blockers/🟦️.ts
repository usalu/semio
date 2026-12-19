/** 🚧️ Fleet blockers, the TypeScript twin of the Rust crate `semio-framework-repo-blockers`: event-sourced blocker reports with fingerprint deduplication, triage and ranking over one append-only `semio.event/1` log per origin at `<root>/.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`, byte compatible with the Rust store and sharing its `.lock` sidecar lock.
 * @see ./🧬️schema/🔣️.json
 * @see ./README.md */
export * from "./📐️model/🟦️.ts";
export {cutCodePoints,loneSurrogateEscape,wellFormed,wellFormedJson} from "./✂️text/🟦️.ts";
export {byBytes,fingerprint,jaccard,normalize,tokens} from "./🔑️fingerprint/🟦️.ts";
export {normalizeHost,origin,validId,validOrigin,type Environment} from "./🏷️origin/🟦️.ts";
export {declared,decode,gate,judge,problems,warningRow,type Event,type Problem,type Warning} from "./🛡️replay/🟦️.ts";
export {canonical,closesCycle,fold,rank,score,similar,unresolved,type Folded,type LogRecord} from "./📈️projection/🟦️.ts";
export {float,listed,listing,table,TABLE_LANGUAGES,valueJson} from "./🪞️wire/🟦️.ts";
export {Blockers,Store,StoreError,checksum,nowMs,type Interrupt,type StoreEvent,type StoreInput} from "./🗄️store/🟦️.ts";
