# Renderer and font prerequisites: final-build preparation

Read-only physical check 2026-12-30 07:49 UTC; no build or browser. All four owner manifests and payloads exist under `.cache/b/p/m`. SHA-256 below is freshly computed from the exact core or font bytes, not a source cache key.

| Owner | Artifact | Bytes | SHA-256 | Retained evidence |
|---|---|---:|---|---|
| Surface Cargo `:wasm-package` | `browser/release/wasm-packages/c31d3002bfa916304f57c297/framework_surface_bg.wasm` | 4599107 | `06780b7ba48d67081a763e90484c827f0adc11a052bbcd891c56ace6f372b3b2` | wasm validation `20261228T120207035Z-53217-4rrcw6`; six behavior tests `20261228T131650748Z-48786-i8g87x` |
| Editor Cargo `:wasm-package` | `browser/release/wasm-packages/901f7777ac37d0b41cc143fe/framework_editor_bg.wasm` | 2999164 | `3736a3f10bc0adf98faf2eb9a58b6e6e76f6f99828245795ba660f51e11393c1` | owner job 73981; validation and JSDOM `20261229T120336855Z-24758-pbbd8i` |
| NodeGraph Cargo `:wasm-package` | `browser/release/wasm-packages/0eac234ec2c308c96333b196/framework_os_node_graph_bg.wasm` | 6114625 | `a59932ee11cbd9c9ae11030927299056ff42d3da6ee2ac2181111281eb2cb8a1` | emitted module and Three.js `20261229T132227468Z-48980-4tsokd` |
| `infinite:fonts` | `infinite/release/fonts/🔤️guestslim-typst-fonts.bin` | 8757072 | `05c4bbb7d07a3ee0c77274d546a3a4c5942366ccbc82eedad18b4885aa21fc5a` | 17-face validation `20261229T120403872Z-25777-cs4fwy` |

The three `.semio-artifact.json` files name their exact Surface, Editor and NodeGraph Cargo wasm-package owners and list JS, declaration and Wasm outputs; the font manifest names `infinite:fonts`. In `20261230T074935425Z-17553-skjpu6`, a physical comparison of all `.rs`, `.toml`, and `.ts` files beneath the three owner directories against immutable e4 `/Users/ueli/.l/3f08/c/e4eedb829d55` found no changed, added or missing files. This is a bounded e4-to-live owner-directory comparison, not a comparison with the actual earlier producer input receipts, a full transitive dependency closure, a font source comparison, or a full wire-compatibility check. UI/boot and shared owners outside those directories have changed, so e4 locality does not establish that the emitted declarations remain compatible with every currently mounted consumer. No specific mounted owner or wire invalidation was established by this check.

**Verdict:** retain these physically identified packages as reuse candidates; wait for the real selected owner/input custody and site assembly checks before calling them fresh for the final cut. Producer manifests and matching historical hashes prove artifact identity, not current input-key equivalence. If the normal owner reports an exact admitted input-store match, reuse through that owner; otherwise its ordinary release producer must run. The Energy local bundle, matching component receipts, and actual browser acceptance are still required; an existing package alone is not the final candidate. See `energy-browser-prerequisites.md`, `release-20261229-progress.md`, `frontend-assembly-preflight-0453.md`, and `renderer-release-cache-audit.md`.

## 17:38 UTC recheck

The four historical paths currently resolve to an empty products mount directory, so none of their bytes or manifests can be revalidated through that mount right now. The 5,605,728,256-byte products backing image and its image record remain present. Cache status also reports the products image ledger separately from its unmeasured mounted contents. This shows an unavailable current view, without establishing cache deletion or payload corruption. The compiler parent and child are separate storage and their mounted contents do not substitute for the products view. Recheck all four identities through the actual owner when the release reaches browser dependencies. No mount, image change or substitute build was initiated.

The cache ledger reports the host 16.82 GiB below its configured 41 GiB reserve and estimates 1.15 GiB of eligible loose collection. That estimate alone cannot restore the reported reserve. The Energy build still waits for memory before its initial grant. The existing products image was left to the release owner.

## 17:42 UTC recheck

The managed retired-cache preview finished with no eligible targets and no removal. Its final ledger showed 2.54 GiB on the products partition. Once the products view became available again, all four historical files and their adjacent owner manifests were present. Fresh SHA-256 and exact sizes matched the four rows above in `20261230T174228954Z-39406-6ozx3o`. These are identified reuse candidates; the component and local bundle owners still need to admit the current source, actions and dependencies.
