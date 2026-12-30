# Cached prototype assembly assessment — 2026-12-27

The owner manifest at `.cache/b/p/m/vite/prototype/0fb88d865a3a1029/out/.semio-artifact.json` identifies `play:procedural-site`; all listed files exist, including the flow, surface, editor and node-graph Wasms. This is a filename inventory, not a digest or a binding to the current catalog or source cut.

The cached browser modules include procedural, flow and six flow extensions. The procedural package has a prototype component receipt and source/transpile receipts. Browser-support preview2 and shard, infinite fonts, and nested canvas guest and port asset manifests exist. Presence alone does not establish a complete or compatible assembly.

The site owner derives routes through `playRuntimeAssetSources`, copies declared browser artifacts with `copyBrowserArtifacts`, checks component identities and profiles with `requireSiteComponentV1`, and creates the trial description through its site manifest/check helpers. Importing `playRuntimeAssetSources` with Bun currently fails: `framework/.../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts` cannot resolve `../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🟦️.ts`. Reported as repo blocker `g1-m02-410`.

No assembly script was prepared: the trusted route cannot currently be loaded, and neither the compatibility of this independently cached bundle and catalog nor the entire output package has been established. No build, assembly, browser run, or Pages operation was performed. Resolve the module graph and rerun owner-based validation before attempting a trial; any resulting package remains a trial and requires browser verification, without claiming matching source cuts or release provenance.

## Focused helper route

The narrower distribution, component receipt, deployment route, canvas staging, site check and publish helpers import successfully. The cached generated catalog currently describes procedural, flow, draw, brep and math; other cached extensions are not in that catalog. Their five receipts admit the prototype profile and their descriptors agree on app channel 27, which does not establish the cached host channel. The ticket-only assembly uses these exact catalog entries and the owner source paths; its trial manifest makes no source-cut claim.

The first assembly was run by the coordinator and published 210 files to generated/poc-cached. The owner checker found the expected trial marker, a missing public og.png, a 126,089,776-byte flow Wasm exceeding the site 100 MB file limit, and a 54,882,520-byte compressed flow core warning. The site source contains og.png. Compatibility is being tested separately.

A separate poc-compact-assembly.mjs prepares generated/poc-compact: it copies the authored public directory as the site owner does, invokes the owner debug-section stripper on staged raw Wasms before inventory, and validates each raw Wasm both before and after stripping. The script passed Node syntax checking but has not been run; Bun feature support and actual size savings are unverified. It leaves the original generated/poc-cached trial untouched.
