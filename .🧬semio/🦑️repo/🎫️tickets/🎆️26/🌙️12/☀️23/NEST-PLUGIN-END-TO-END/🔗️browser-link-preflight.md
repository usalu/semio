# Browser link preflight

The production distribution uses the live workspace from `findWorkspaceRoot()` and links the browser contribution with `linkDistributionEntry` before invoking Vite. Nest 2D and 3D select the same contribution and browser entry; the entry selects the variant at runtime. The frozen native component is separate from this source lookup.

On 2026-12-30 the direct production linker checked 2,531 modules and reported three missing exports: `World3dHoverSyncContext`, `afterFolderCaptureRetirementV1`, and `world3dPicturedV1`. The previously reported `BrowserCustodyUnavailableV1` was no longer missing. The live workspace may change concurrently.

Run from the repository root:

```sh
repo tools exec --light bun -- -e 'const workspace=process.cwd();const base="./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";const {loadDevContribution,resolveDevContributionFile}=await import(base+"/🧩️contribution/📥️loading/🟦️.ts");const {linkDistributionEntry}=await import(base+"/🚚️distribution/🔗️linkage/🟦️.ts");const contribution=loadDevContribution(workspace,{devContribution:"✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🧬️schema/🔣️.json"});const result=await linkDistributionEntry({workspace,entry:resolveDevContributionFile(workspace,contribution.browserEntry,contribution.ownerRoot),rendererRoot:workspace+"/"+base.slice(2),renderer:"react",progress:n=>{if(n%500===0)console.log("Linking",n)}});console.log(JSON.stringify({modules:result.modules,problems:result.problems},null,2));if(result.problems.length)process.exitCode=1'
```

On 2026-12-30 at 04:43 UTC, removed the stale `ICON_SOURCE_ROOT` re-export from the drawing barrel; its layers module defines no such export and no other UI source refers to it. The same production linker passed on the live Nest entry: 2,537 modules, zero problems.

At 05:40 UTC the concurrent layers owner defined `ICON_SOURCE_ROOT` as `semio.sourceRoot`, marking a loaded glTF instance root. Restored its drawing barrel export. The link probe confirmed that error resolved across 2,545 modules; it reported independent missing `readTopology` and two missing window-focus file references.

## January 1 live distribution verification

The stock distribution linker rejected the Nest browser entry because the shared pending-picture decoder imported a missing policy schema. Its source-budget regression also imported a missing fixture. Both authored assets are now present. The policy adopts the existing 1,024-pixel picture preview side and the established 16,777,216-source-pixel budget used by the adjacent picture limits fixture. No decoder or transfer behavior was changed.

The exact linker initially reported the missing file over 2,634 modules in 20270101T063630900Z-30516-2ha8ix. Its rerun resolved 2,635 modules with zero problems in 20270101T063748345Z-40355-pe8wvf. All 45 focused pending-picture tests passed in the live directory with jsdom in 20270101T063828843Z-45391-w85ivq. The source-pixel bounds test includes independent SQLite comparisons at the limit and immediately above it in either orientation. The first unscoped Vitest run selected cached snapshots as well and used the Node environment, so it was replaced with the exact source directory and jsdom. This preflight does not produce either native browser release variant.

After the WGPU natural-file adapter, bounded browser custody and plural picker were added, one stock link invocation verified both live entries: 2,635 React modules and 1,200 WGPU modules with zero unresolved links in 20270101T065941829Z-888-md7pfl. The adapter's five focused tests also passed. This checks module linkage and the isolated custody laws. The WGPU Rust target and end-to-end picked-file transfer still need native and mounted verification.

## Linked after restoring the native sphere and texture imports

The live React distribution was first blocked by `sphere-difference.ts` and `🖼️texture-encoding.ts`. The bounded texture MIME classifier preserves the parser's existing PNG and JPEG signature conventions. The sphere path now places and corroborates both sphere operands, snapshots the native worker streams, rejects invalid certificate, rim, surfaces and manifold topology, reconstructs the source-separated cut mesh, and preserves analytic linework and section metadata in their proper frames. The existing sphere path is available when a native request is unsupported; malformed output cannot become a rendered certified mesh. The live React and WGPU distribution links passed with 2,638 and 1,202 modules respectively in `20270101T082535560Z-32809-acxjgk`.

The reconstructed native-style test result comes from a physical intersection fixture checked independently with Three.js. This verifies adapter behavior, bounds, stale placements and cancellation. A browser visit using the real compiled native worker has not been established. [Adapter audit](missing-native-sphere-route.md) and [texture reader](texture-encoding-linkage.md)

A later shared Store checkpoint observer added two unresolved exports. The Directory wire decoder and bounded HTTP reader now share the already established 67,485,702-byte cap. Its existing neutral pair contract passed 21 assertions in `20270101T083619594Z-59868-xxtfnv`, and the decoder distinguished the exact inclusive bound from the first excluded byte in `20270101T083633168Z-60384-pvwgbf`. The Store check-in and observer now share the acknowledged-head predicate. The official live link check resolved all 2,640 React and 1,204 WGPU modules with zero failures in `20270101T083735525Z-62935-qmfph4`.

The stock production linker passed after the stock, pin and target-draft changes with 2,641 React modules and 1,204 WGPU modules. Run 20270101T110047110Z-70894-s3mb8q reported zero unresolved links. This probe covers live browser source linkage. The native release remains a separate build.
