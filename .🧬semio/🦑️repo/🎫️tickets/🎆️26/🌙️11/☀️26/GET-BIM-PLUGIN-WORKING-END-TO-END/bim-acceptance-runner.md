# BIM Acceptance Runner

`bim-acceptance-runner.mjs` accepts an absolute source capture, an absolute provenance receipt from the actual successful run, the exact served component SHA-256, and one or more relative `--source` paths. Supply every changed compiler input that the run must attest. It checks each input independently against the WASM compiler provenance and pinned source, invokes the existing publication verifier with streamed core hashing, and requires the served manifest to match the local publication and declare the classified Viewer command. It repeats publication verification after the browser sequence and checks receipt and manifest stability after each scenario.

The ordered scenarios are House Viewer only, full House, full Office, and edited Demo with archive round-trip and camera verification. Before each full scenario, any existing same-name download is moved into the run evidence directory; after successful smoke, the newly created download is moved there and parsed by the existing independent oracle with `ifcopenshell==0.8.4.post1`. The pinned `uv` invocation uses offline mode, so an unavailable cache stops the run instead of fetching packages. The smoke and oracle must both succeed before the next scenario begins. Browser failure, missing output, manifest drift, source drift, unverified provenance, or component mismatch stops the run. The runner preserves prior downloads in the evidence directory.

Invoke from the workspace root after the publication on port 6307 has completed; substitute the actual run receipt and served component SHA and repeat `--source` for the other changed files:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-acceptance-runner.mjs' --source-root '/Users/ueli/.l/3f08/s/bim-example' --provenance '/absolute/actual/run/provenance/cargo-unit-provenance-release.json' --component-sha256 '<full served wasmSha256>' --source '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs'
```

Six lightweight tests passed through `repo tools exec --light bun -- test` for argument validation, Viewer classification, provenance checks and path normalization, scenario flags and capacity, order and fail-stop sequencing. The previous actual compiler receipt records the changed command route under the pinned capture in the expected shape. The local uv wheel cache contains IfcOpenShell 0.8.4.post1 for Python 3.12 on macOS ARM64; the availability of its entire dependency set was not verified. This preparation started no browser, build, install or IFC parse; browser acceptance remains dependent on the actual successful publication. Generated evidence must be removed when the ticket is closed.

## Optional World Format Checks

Add `--formats world` to an invocation containing the `house` scenario to download GLB, gbXML and SVG after the normal IFC check. The runner moves old files aside, checks the new filenames, and parses the downloads using the existing three.js GLTFLoader measurement and the lxml gbXML schema, geometry, and SVG checks. Set `PYTHONPATH` to the provisioned environment if the current interpreter cannot import lxml, NumPy, or Shapely. The added runner tests passed, and all three parsers passed against the committed House fixtures. Browser download verification is pending.

House has authored issues and sheets. BCF export is an Issues-panel tree action, and sheets PDF is a Sheet-window measure. Verify navigation to both controls in the published build before checking the downloads with the existing BCF lxml and PDF pypdf oracles.

Use `--url http://127.0.0.1:6308` when testing a second local playground. The same origin is used for served receipt verification, component checks, and Chromium. Port 6307 remains the default.

The Demo archive case needs a writable local data root. React reserves 134 UTF-16 units for the document folder and its longest genesis staging suffix in addition to the data root itself. On this checkout, an isolated one-character root `🗑️generated/a` leaves a total of 255 units. The same saved archive is rejected under the longer auto-generated scratch names. For an exact full run, hold the producing source cut until both publication checks have finished. The runner fails if the managed cut expires.

## Holding an Existing Managed Cut

For an existing producer checkout, add `--source-cut '<full 64-character lowercase source digest>'` and use its managed checkout path as `--source-root`. Run from the originating workspace root with `repo tools exec --light bun`. The runner uses the repository's `withExistingCheckoutSnapshotV1` to acquire its shared generation lease and holder before provenance and publication checks, keeps them through the browser sequence and final publication check, and releases them on success or failure. It refuses an invalid managed root, a different origin, or a full digest mismatch before running acceptance. The normal invocation without `--source-cut` is unchanged. This option only holds an existing valid checkout; it cannot recover an expired checkout or reconstruct the source from live files. The provenance and component arguments must still identify the actual producing run.

The parser and mocked holder lifecycle tests pass through `repo tools exec --light bun -- test` (11 tests). This does not claim an actual managed-cut browser acceptance run.

## Optional Installed IFC Reader

Add `--ifc-reader installed` to use the registered lightweight Python and its existing `PYTHONPATH`. The same Python process requires both the installed distribution metadata and imported IfcOpenShell module to report exactly `0.8.4.post1` before running the oracle; a missing or different version fails. Without the option, the pinned offline uv invocation remains the default. On this host the provisioned path is `.cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages`, relative to the workspace root; select the appropriate already-provisioned path on another host. The version-checked invocation parsed the existing Demo Audit 42 IFC successfully, and all 12 runner tests passed. This does not claim a new browser run.


## Isolated House Export Phases

Add `--scenario house --house-isolated all` to the normal provenance-pinned runner invocation to execute IFC, GLB, gbXML, SVG, BCF and sheet PDF in order, one fresh Chromium process per phase under the unchanged 3072 MB reservation. Each phase selects the unedited House, performs its regular editor and viewer checks, downloads exactly one fresh named output, runs the applicable independent oracle immediately, and checks the same served receipt and manifest before continuing. The runner saves those publication records with per-phase logs and artifacts in its evidence directory, holds any requested managed source cut throughout, and verifies publication before and after the full sequence. `--formats` cannot be combined with this mode. Omit the option for the original combined smoke.

The combined run `20261208T231620645Z-94587-e0be7l` downloaded IFC and GLB before Warden terminated its browser tree during gbXML; accumulated retained memory is not measured. Isolating phases avoids carrying the prior outputs in the same browser, but does not establish a bound for an individual export or prove the combined sequence. Any single phase that exceeds the existing admission remains a failure.

Sixteen runner and input-mode tests pass (`20261208T235959785Z-75730-t46ea5`); Bun parses the smoke TypeScript, individual gbXML and SVG parser routes pass their committed House fixtures, and the existing BCF/PDF oracle passes its two fixture and corrupt-input tests. No isolated browser run has been started; BCF and PDF House-specific output remains to be verified against actual downloads.

The runner also accepts selected isolated formats in the requested order, for example `--scenario house --house-isolated gbxml,svg,bcf,pdf`. This can resume the unverified formats without repeating completed ones against the same verified publication. Duplicate, unknown, empty and mixed `all` selections refuse before browser admission. `all` still expands to all six. The independent SQLite fixture passed with the full 19-test harness (`20261209T032857014Z-3121-gfz8vc`) after the selection test exposed the original restriction (`20261209T032840492Z-2730-eq5x75`). Isolated formats retain the full editor precondition and use a separate House Viewer scenario. They do not reopen Viewer after each export. See [the PDF and BCF navigation checks](bim-isolated-export-preconditions.md).


## Isolated gbXML Diagnostics

Add `--gbxml-diagnostics observe` together with `--scenario house --house-isolated gbxml` (or an isolated selection that includes gbXML) to observe guest diagnostics during that phase. The runner sets `BIM_SMOKE_GUEST_DIAGNOSTICS=1`, `BIM_SMOKE_GUEST_CONSOLE=observe`, `BIM_SMOKE_GBXML_GUARD=1`, and `BIM_SMOKE_GBXML_PROCESS=1` only for isolated House gbXML. Other phases do not inherit those flags, and normal gbXML execution keeps diagnostics off. Aggregate `--formats world` and `--formats all`, selections without gbXML, other modes including console suppression, and duplicate options are rejected.

The new regression failed before implementation (`20261209T103406982Z-82337-mwwxye`) and the focused managed Bun suite passed all 17 tests afterward (`20261209T103504213Z-83587-9cn4v1`). A shared JSON fixture is independently checked with SQLite. These tests did not launch a browser or compiler and do not establish an actual export result.

## Static acceptance lifetime

The scenario child originally tried to close a `site` binding owned by the main function. This turned a successful child exit into a reference error and left the static server listening when main rejected invalid provenance. Two real lifecycle checks reproduced the failures (`20261227T150324290Z-14633-3j93lg`). Child cleanup now owns only its signal listeners and evidence stream. The main function closes the actual static listener when acceptance finishes or throws. The complete harness suite passed 29 of 29 tests (`20261227T150340494Z-15523-j147v4`). This verifies the acceptance harness lifecycle. A released site still needs the actual scenario run.
