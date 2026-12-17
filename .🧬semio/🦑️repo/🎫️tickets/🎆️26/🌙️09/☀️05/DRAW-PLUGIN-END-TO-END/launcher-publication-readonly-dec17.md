# Launcher Publication Read-only Recheck Dec17

The managed capacity status sample recorded the existing tooling-publication grant for PID 91719, parent PID 91709, exact command `repo run repo-mcp:install`. It had reserved 2,048 MiB, observed about 1,199 MiB and elapsed about 1,192 seconds; Warden was calm. Its owner run `20261217T102408053Z-91709-jhs85o` remained running. The install progress metadata named PID 91623. These observations are not a successful install or release receipt.

The owner's latest log repeatedly reported that live promotion refused because `📦️dependencies/🏗️native/🟦️.ts` imports missing `./🐍️python.ts`, with execution continuing from earlier sealed snapshots. A current independent directory read confirmed the import and missing file at observation. The shared tree may change again; this report did not alter it or restart the owner.

The installed generation pointer remained `e3d0c7b9d2880c8f791499bb6b15c3495c2894766a3e31f22c13e81b8aa65214`. The Darwin ARM64 green shelf still had 24 records and the same newest generation `9b591e1e9f6fd79b91877f776c92bd09c3e2275dbb55a1da2ec8a316b38f6fd2`; its publisher's retirement record remained true. No newer candidate or successful adoption was observed. No signed fleet call was retried, no build was started, and no existing process was stopped.


## Missing Python Owner Source

The live importer requires `prepareOwnedPythonDependenciesV1(project,workspace,invocation,control,reusePythonReady)`; no live alternate definition was found under bootstrap. The approved root implementation seal `63f20d8b4235ca01b6cf0db5ab575438c2d9dfd66cd5f75e356c5b1787ee90f0` contains an exact row for `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🐍️python.ts`. Its decoded 11,186 bytes independently hash to its declared `08ccd1401258dc773c63511d5567df76085116c6dc43a873fc684c0dbbc4df4b`, and export the required five-argument function and `isOwnedPythonReadyV1`. Manifest `6b656c1f...` holds the same content; an older `2e24c861...` copy has a four-argument signature and is not equivalent. The approved manifest is under `.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/63f20d8b4235ca01b6cf0db5ab575438c2d9dfd66cd5f75e356c5b1787ee90f0.json`. The row's base64 is a recovery source, not proof why the live file disappeared. No source was restored by this audit.
