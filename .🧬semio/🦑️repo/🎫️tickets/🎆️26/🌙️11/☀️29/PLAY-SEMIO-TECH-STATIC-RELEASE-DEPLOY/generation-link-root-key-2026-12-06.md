# Generation key must name the link root (2026-12-06)

## Cause
`javascriptDependencyContentKeyV1` (Dec 5 22:35) dropped the checkout root from the key so generations could be shared across checkouts. A generation is not checkout-neutral: bun writes absolute workspace links (`node_modules/semio-framework-canvas -> <checkout>/...`) into it. Generation `j/bd2fe91076c1fd4b7dd6` was built from the live tree, so every snapshot lane that shared it resolved workspace imports into `/Users/ueli/Documents/semio`, which closed-authorizer source admission refuses.

## Fix (honest content addressing)
- `💾️storage/🟦️.ts`: the key input gains `linkRoot` (canonical absolute path, validated), hashed after `members`. The producer passes `resolve(workspace)`. Two roots give two generations, one root a stable one.
- `javascriptDependencyWorkspaceLinksConfinedV1(linkRoot, links)` (new, pure): true only when every link target resolves under the link root.
- Removed the foreign-checkout rebase (`sourceTails` and its loop) from `relocate` in `readJavascriptDependencySourceOwnerCandidatesV1`. The refusal message `Confined bounded declared provider link required (unconfined|overlong|hops|cycle, hop N): "<path>"` is kept.
- Fix (b) (per-consumer receipts, lane link keep in `snapshotBindDependenciesV1`) is left as is: with one root per generation it is harmless and still correct (a lane link resolving to its own generation is kept); it is now redundant for the sharing case and can be simplified later. Not touched to avoid an unverified wider change.
- Ready receipts still carry neutralized Source links; since generations are per root this is only cosmetic.

## Tests
- `💾️storage/🧪️tests/🗝️content-key/{🔣️.json,🐍️.py,🟦️.ts}`: fixture rows with `linkRoot` (same root same key, other root other key, lock byte, nested scope), non canonical link roots refused, `links` rows for confinement (own root, foreign checkout, relative escape, prefix sibling); Python oracle computes keys and confinement. 3 pass.
- `💾️storage/🧪️tests/👓️reading`: `foreignCheckoutCases` now `[foreign-checkout -> refused]`, test renamed "refuse foreign checkout provider links"; the Source generation oracle includes the link root.

## Next release run
The key layout changed, so no existing generation matches: `j/5736b326...` and `j/b75751b4...` (old key with the source root) will NOT be reused. The lane `source-bf30dda1` builds fresh generations linking into itself (bun install from its warm bun cache); `j/bd2fe...` and the other six 22:54 shared generations become unreferenced and are retired by the normal generation retention. The running release pins old tool code, so stop and rerun it.
