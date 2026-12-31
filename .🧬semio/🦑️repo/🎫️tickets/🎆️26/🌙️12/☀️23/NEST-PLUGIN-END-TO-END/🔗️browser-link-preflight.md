# Browser link preflight

The production distribution uses the live workspace from `findWorkspaceRoot()` and links the browser contribution with `linkDistributionEntry` before invoking Vite. Nest 2D and 3D select the same contribution and browser entry; the entry selects the variant at runtime. The frozen native component is separate from this source lookup.

On 2026-12-30 the direct production linker checked 2,531 modules and reported three missing exports: `World3dHoverSyncContext`, `afterFolderCaptureRetirementV1`, and `world3dPicturedV1`. The previously reported `BrowserCustodyUnavailableV1` was no longer missing. The live workspace may change concurrently.

Run from the repository root:

```sh
repo tools exec --light bun -- -e 'const workspace=process.cwd();const base="./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";const {loadDevContribution,resolveDevContributionFile}=await import(base+"/🧩️contribution/📥️loading/🟦️.ts");const {linkDistributionEntry}=await import(base+"/🚚️distribution/🔗️linkage/🟦️.ts");const contribution=loadDevContribution(workspace,{devContribution:"✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🧬️schema/🔣️.json"});const result=await linkDistributionEntry({workspace,entry:resolveDevContributionFile(workspace,contribution.browserEntry,contribution.ownerRoot),rendererRoot:workspace+"/"+base.slice(2),renderer:"react",progress:n=>{if(n%500===0)console.log("Linking",n)}});console.log(JSON.stringify({modules:result.modules,problems:result.problems},null,2));if(result.problems.length)process.exitCode=1'
```

On 2026-12-30 at 04:43 UTC, removed the stale `ICON_SOURCE_ROOT` re-export from the drawing barrel; its layers module defines no such export and no other UI source refers to it. The same production linker passed on the live Nest entry: 2,537 modules, zero problems.

At 05:40 UTC the concurrent layers owner defined `ICON_SOURCE_ROOT` as `semio.sourceRoot`, marking a loaded glTF instance root. Restored its drawing barrel export. The link probe confirmed that error resolved across 2,545 modules; it reported independent missing `readTopology` and two missing window-focus file references.
