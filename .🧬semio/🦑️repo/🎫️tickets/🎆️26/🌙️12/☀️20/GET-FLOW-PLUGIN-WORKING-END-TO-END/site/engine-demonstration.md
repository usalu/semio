# Local Flow engine demonstration

This standalone loopback demonstration uses the existing packaged Flow `DagSession`, NodeGraph `GraphSession`, and `EditorSession` WebAssembly. It is an engine demonstration, not the Flow application, its evaluator, or an official Pages release. It requires the existing managed artifacts in `.cache/b/p/m/browser/release`; the cache can be retired independently and is not a distributable release.

From the repository root, start it with:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/engine-demo.ts
```

Open the printed `127.0.0.1` URL. The page changes the real DagSession camera and round-trips its snapshot, selects the two genuine GraphSession scene nodes, and sets/replaces real EditorSession text. The language-neutral input fixture is `engine-demo.json` at the ticket root. To repeat the installed-Chrome check, pass the printed URL to `repo tools exec --light bun -- <ticket>/engine-demo-check.ts <url>`.

Chrome 159.0.8154.113 executed all three packages with no page errors, selected `shape` and `shape@mesh`, replaced `Länge 17` with `Zahl 17`, and round-tripped the Flow snapshot. SQLite independently supplied the camera delta, selected IDs and text expectations (run 20261227T124827397Z-9877-9ndbbi). A full-page screenshot is at `🗑️generated/engine-demo.png` (PNG signature verified, 218500 bytes). It does not prove first-visit application behavior or candidate acceptance. The current bilingual loopback server is left running at `http://127.0.0.1:55870/`; the earlier English server remains at `:55585` for continuity.

English and German are selected by `?lang=en` or `?lang=de`, otherwise a supported browser language; an unsupported or absent selection shows a language chooser. Installed Chrome verified both localized controls and the chooser in run 20261227T125047380Z-16294-92n1e5. The reusable check is `repo tools exec --light bun -- <ticket>/engine-demo-language-check.ts <url>`.

An independent loopback fetch at 12:57 UTC checked the response type and SHA-256 of all three served Wasm binaries against their managed release artifact bytes (`20261227T125721340Z-46884-p6fiy8`). The proof completed before the 14:00 CET deadline at engine scope.

The standalone server was reorganized into readable `engine-demo.ts`, `engine-demo.html`, and `engine-demo-client.js`, preserving routes and behavior. An ephemeral server passed the Chrome engine/SQLite check (20261227T125819536Z-52514-x419if) and bilingual/chooser check (20261227T125819545Z-52515-ndyow7), then stopped. The announced servers remain running.

## Packaged graph scale probe, 27 December 14:46 UTC

Installed Chrome 159 used the real packaged GraphSession on isolated 200-, 2,000- and 10,000-node scenes. SQLite independently supplied every selected ID. Selection and readback passed for 200 and 2,000 nodes, with 2,000-node scene synchronization at 11.1–15.8 ms and selection at 1.9–2.7 ms across four trials. On a 10,000-node scene, synchronization and selection returned, but selected ID readback failed at `selectedNodeIdsJson` with `2583.native encoding ownership exceeds caller limit`. The current Rust GraphSession encoder has a fixed 256 KiB ownership bound and the browser graph surface uses that read. This package-level probe does not exercise drawing or Flow evaluation. The root-level `engine-scale.json` and `engine-scale-check.ts` are the reproducible input and installed Chrome probe (`20261227T144637811Z-94991-fevkc0`).

At 14:58 UTC neither loopback listener was reachable. Restarted the bilingual engine demo at its announced address `http://127.0.0.1:55870/` through the registered Bun tool and verified a 200 response for the genuine fixture (`20261227T145843442Z-25404-bmfkze`). The independent Chrome scale harness now initializes the Graph package itself. Its named `--baseline-json` run reproduced the old binary's 10,000-ID refusal after 64.7 ms synchronization and 13.7 ms selection, and verified every ID at 2,000 nodes with SQLite (`20261227T145848022Z-25510-d9io97`). The default harness calls the new typed port and awaits publication of the rebuilt package. The linked demo remains engine scope. [Selection port and focused tests](graph-selection-scale-audit.md).

## Rebuilt Graph engine, 28 December 04:03 UTC

The loopback demo now uses the published typed Graph selection API on the same address `http://127.0.0.1:55870/`. Installed Chrome selected both scene nodes, round-tripped the Flow state, and applied the Editor text change without errors. A separate run passed the English and German controls and the explicit language chooser (`20261228T040301281Z-54951-z4o3vw`, `20261228T040311851Z-55747-y390zc`). This remains a demo of the separately packaged engines.
