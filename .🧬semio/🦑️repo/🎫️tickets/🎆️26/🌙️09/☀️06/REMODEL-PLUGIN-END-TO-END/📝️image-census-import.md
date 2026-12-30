# Native image census import investigation

The live importer is `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts:7`. Its `🔬️census/🟦️.ts` leaf is absent in the live tree and in both retained trees `/Users/ueli/.l/3f08/c/bdc1dbcff86d` and `/Users/ueli/.rb/o/34f9/c/96f2f8b5bdf3`; neither retained detach file imports the leaf.

The retained `bdc1dbcff86d` detach file, lines 142–157, supplies the comparable existing backing probe: check image attachment inventory first, then run `lsof -F pc -- <image>`, parse holders, and exclude own PID; census failure means held. The live caller at lines 157–176 adds a synchronous `census(image)` returning a PID list or `undefined`; an answered list excludes own PID, while `undefined` falls back to the same lsof path. Live `requireNativeImageCensusV1` at lines 111–124 validates complete records, accepted exit statuses, and relevant diagnostics. The adjacent `🧬️schema/🔣️.json` declares lsof arguments and accepted statuses, but no system census contract was identified there. No matching `proc_pidinfo`, `proc_listpids`, or census implementation was found within the native-build subtree. The retained fallback is concrete comparable behavior; the inspection did not establish an authoritative system-call implementation.

Read only; no source changes or rebuild.
