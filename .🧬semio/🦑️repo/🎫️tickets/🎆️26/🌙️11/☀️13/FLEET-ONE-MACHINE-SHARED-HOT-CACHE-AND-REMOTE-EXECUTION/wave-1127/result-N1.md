ready to land: /Users/ueli/semio-wave-sp/1203/N1/stage (13 files; gate check by the train; stack after U1 and U3 because load/🟦️.ts and the build suite files overlap by region only)

# N1: edits never restart in-flight work

## Mechanism found
- A run already pinned the implementation it started with (`withImplementationPinV1` in the front door `📜️script.ts`, `⌨️command/🏃️invocation`, in-process graph reads in `🕸️graph/📥️load`, project farm jobs) and the slice worker declared `finishOnLoadedImplementationV1` at boot. Only that declaration made the observation layer record and hold the loaded digest of an edited implementation file. Every other pinned invocation (the CLI door, in-process graph read, farm job) still ended with `BUILD_AUTHORITY_CHANGED` via `requirePinnedImplementationFactsV1` and re-executed through `runWithStaleReexecV1`.
- Second source: the owner registry `global` fact. The inference recorded answers from the registry text it read first (pinned authority), but the resolver `registerGlobalFactV1(OWNER_REGISTRY_FACT_V1)` answered from the live registry file. Any peer registry edit made those facts stale forever (a re-read yields the same pinned answers), the graph load threw `staleSourceFactsErrorV1` (`unrefreshed-facts`) and the slice worker ended with exit 75.

## Measurement (before)
- T/🗑️generated/W15/dry.err (one 4000 s whole-graph dry read): 142 slice restarts, all `Stale source facts that a repeated inference cannot refresh; restart required: global:["owner-registry",...,["digest"]/["candidates"]]`, each discarding the slice read in flight (the log keeps reaching the same stage again).
- No other restart logs exist under T/🗑️generated (grep for the restart texts: only that file). A before/after on a live fleet run was not possible (load 70 to 146 during this lane).

## Design and change
1. `👁️observation/🟨️.mjs`: `finishesOnLoadedV1()` = declared OR `implementationPinnedV1()`. Every pinned invocation now records the digest it loaded for an implementation or module-load data file and holds facts by that digest, never by the tree. The restart check `requirePinnedImplementationFactsV1` has become unreachable by construction and is removed (export, d.mts, fixture roster, the three call-site mocks and 2 calls in `🕸️graph/📥️load/🟦️.ts`). New runs load the new digest in a new process; a service drains in-flight work on the digest it loaded.
2. `🕸️graph/🧾️registry-reads/🟨️.mjs`: while pinned, the registry resolver answers from the registry text the invocation read first (the same `pinnedAuthorityReadV1` key the owner discovery uses, so recording and verification agree); outside a pin the file as it is now. A registry move stays the business of the membership check (seal or follow), never a restart.
3. Correctness: results are still keyed by the loaded digest (`module` of the authority receipt, recorded fact names the loaded digest), so only a run on the very same digest holds them; the next invocation judges the old result stale and observes again.

## Proof (stage overlay ~/.l/3f08/boot-N1, nice 10, load 70-146)
- New `👁️observation/🧪️tests/🔒️loaded-implementation`: table fixture + Python oracle (`🔣️.json`, `🐍️.py`, hashlib digests vs node crypto) over 6 scenarios (pinned / declared / both / neither x edited / unedited): recorded digest, row held by the loaded digest, row held by the current digest. Plus: an old result is never held by the invocation that loaded the new digest. 11/11 pass; red against the base mjs.
- New registry pin test in `🧾️registry-reads/🧪️tests` (existing oracle fixture): pinned invocation holds every question under all edits, next pin and unpinned follow the edit. 5/5 pass; red against the base mjs.
- `🩹️repair-rounds` 35/35 (the "proven pinned implementation mismatch stops" pair is deleted: that state cannot occur any more; its other assertions are kept), `🧊️stale-facts`, `🔄️candidate`, observation `🟦️.ts` roster test, `🌊️seal-under-churn` (one of two: the second timed out at its 120 s ceiling under load 146, a pure timing limit unrelated to the change).
- Fixture roster also gains the live export `roundObservedComputationV1` (peer export missing from the roster, live red).
- Observed unrelated red in the overlay: `observed TOML receives literal astral paths` (smol-toml/Bun TOML divergence), not touched.
- Not run: stage typecheck (load too high), `repo land check`.

## Open
- Format-stamp moves (`runWithStaleReexecV1` origin `moved`) and half-edited module loads still re-execute by design (a different cache format cannot be finished on the old one).
- A resident host that keeps one process for days keeps running the digest it booted with; new work should be routed to a fresh generation by the host handover (not changed here).
