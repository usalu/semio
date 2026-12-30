# The component product store answered a hit although Rust sources had changed

Cause: not reused units. Cargo compiles a path dependency of another workspace (hub on `🧰️framework`, `✏️s`) in its
package folder, so its dep-info spells each source from there, through the closed workspace mirror
(`../…/.cache/w/<id>/…`). Finding the dep-info base compared that mirror path with the authored root source, never
matched, and relative sources without a base were dropped without a word. Stored build `wmIJKWG`: 1102 of 1104 checkout
units had no source rows, 434 of them freshly compiled. With the mirror read as the authored file all 1102 resolve
(`inspect-provenance.ts`, `inspect-provenance-base.ts`).

The release provenance (`sourceTreeDigest`) was weakened the same way: it covered the sources of the built workspace's
own members and the manifests and configurations, so activation could not see a framework or plugin source change.
Receipts published before this fix are incomplete.

Fix: dep-info paths resolve to authored files (`🧾️receipt`, `🟦️.ts`); a checkout unit without sources refuses the whole
component provenance (`🧩️component-pass`), so nothing incomplete is stored or published; component product policy
version 2, so stored entries are never answered.
