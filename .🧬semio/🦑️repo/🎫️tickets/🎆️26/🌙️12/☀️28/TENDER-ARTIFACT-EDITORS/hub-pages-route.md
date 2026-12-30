# Tender Pages build route

The native `repo publish os-hub` target packages the collaboration server. The browser build uses the React Semio shell. The Tender variant already declares a browser entry, a Vite configuration and localized site metadata. Its component package registers `s.tender.tendering@1/*#editor` and the component owns the Tendering, GAEB, ÖNORM and SIA artifact identities.

`repo dev browser-site tender release` selects the local browser release pipeline. Its native selection parser admits the command and its release runner builds the scoped browser session, staged component and browser support assets. The release runs independently of a configured `S_HUB_URL`.

The framework Dev `static-site` command accepts the `tender` profile, a built distribution and a separate Pages checkout. The registry profile declares the component startup root and the app identities to verify before packaging. The Tender Pages regression checks registry coverage against the component descriptor and rejects the standalone editor source directory as a publishable distribution.

The direct static-site command dispatched correctly on this machine. Loading stopped at the TypeScript package import in the browser module rewrites. The sibling Pages checkout still contained the standalone editor assets at the time of this audit. No browser release or external publication was attempted during this read-only source audit.

## Integration changes and verification

The shared static-site registry now includes the Tender custom domain. It checks the Tender browser bridge, generated JavaScript and core, publication receipt and manifest. Admission requires all thirteen app IDs from the native descriptor. The Tender shell requests the framework browser document library using the same `staticLocalStorage` setting as Layout and other Semio sites.

The Pages admission test passes with the native descriptor and a fixture file tree. It fails when each of the thirteen entries is removed separately and rejects the standalone source tree. The six Tender site contract tests passed with Node 24. The running Semio MCP catalog listed all twelve native editor IDs across Tendering, GAEB, ÖNORM and SIA. The viewer is present in the native descriptor. The catalog query checked discovery and did not open documents or exercise live UI editing.

The native `repo dev browser-site tender release` run terminated in dependency provisioning. The independent `repo dependencies ensure` attempt reported a 27,890 MiB dependency cache requirement with 8,050 MiB free. The standard release build also hit the source snapshot floor at 7.08 GiB free and reported that automatic cache reclamation found nothing eligible in three passes. The Pages checkout still has the previous build. The integrated browser release needs a successful build, publication admission and browser verification before it replaces those files.

The [baseline verifier](prepare-pages-baseline.py) validates the fifteen files from the last staging receipt against their recorded hashes and produces the one-time input for the publisher's documented `--baseline` option. It passed against the current checkout. The baseline protects CNAME, README and other checkout content from replacement and lets the publisher retire old standalone assets during the integrated release.

## Release gate

Confirm the actual distribution contains the native Tender module and all thirteen apps before packaging it. Test the published shell on a loopback origin with new and reopened artifacts for each of the four kinds. Include local document persistence, actual edits through the shell, format export and a reload. Repeat from the packed Pages tree. The older standalone browser regression cannot substitute for these checks.

The [browser smoke harness](verify-integrated-pages.mjs) is prepared for the packed build. It opens each format through the Semio File menu and checks that the imported artifact reopens after reload. It has passed Node syntax checking. Its browser assertions still require the integrated release.

## Scoped catalog and natural files

The normal browser-site build requires both a catalog reader for the held local publication and a matching browser catalog module. Tender now provides both through its Vite contribution. The catalog accepts the captured Tender component and its registered default editor. It rejects duplicate component entries, a different default editor, a foreign bridge route and activation metadata that differs from the publication. The shared admission implementation checks the resulting browser catalog.

The Semio file picker now reads the Tender plugin's native file claims. The full shell includes these claims alongside its existing catalog. The Tender-only shell offers the formats its own component opens. GAEB files route by phase and SIA files by E1S, CRBX or VAT set. The compound `.sia.zip` suffix takes priority over generic ZIP. An X84 reply still uses the matched bid workflow.

Eight Tender integration tests passed. The file router test checks all twelve native profile suffixes against the Rust profiles and the registered editor descriptor. It exercises the framework's actual picker resolution for both shell catalogs with uppercase filenames and generic MIME types. A dedicated assertion covers the Swiss `.01s` alias. Unrelated XML and ZIP files are refused by the scoped picker.

The original release handle remains live and the graph service reports zero memory available above the host floor. A bounded repository cache collection finished without recovering the space needed for the dependency image. A focused scan found no Tender browser component in the native or browser product caches. The current Pages checkout still contains the prior build.

## Existing-output release audit

The Pages checkout currently contains the earlier standalone `app.js`, `worker.js`, `index.html` and PDF assets, with no Semio component bridge or native component WASM. These are not an integrated release fallback. The generated registry identifies the actual component as `semio_hub_tender_component.wasm` from `🌎️hub/🧩️compositions/📑️tender/🧩️component/📦️packages/🦀️rust`; the component descriptor JSON is metadata and cannot substitute for that executable. A bounded name search did not find that component before it was stopped; the earlier focused native/browser cache scan also found none. This is not a proof of absence across all remote fleet storage.

The native Tender site already narrows its `localTenderCatalog` to exactly one Tender plugin and default editor, and the browser-site release resolves only the selected site distribution, admitted component, browser support/tool and font generations under the release source lane. Thus the intended `repo dev browser-site tender release` is already the scoped route; manually running Vite against the old standalone Pages files cannot produce the missing real component or satisfy source/publication receipt provenance. The existing managed fleet/cache route can reuse a matching admitted source-qualified component if the in-flight builder eventually publishes one, but no matching current-source artifact was established in this audit. Preserve the active build and wait for its result; avoid starting a second compiler or guessing undocumented cache internals. No builds or product edits were made in this audit.
