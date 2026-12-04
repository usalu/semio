# Remote Cache Pressure Export Research

The current owner `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/⚖️pin-budget/🟦️.ts` exports `remoteCachePressureBytesV1`. The server `../🖥️server/🟦️.ts` imports it directly from that owner and invokes it when calculating pressure. Existing owner tests also import and exercise the function.

A lightweight Bun dynamic import of the current owner passed: facts with used 21, cap 16, free 4 and reserve 10 returned 6. No source fix is needed.

The g1-m14 readiness record at `/Volumes/semio-store/v1/origins/g1-m14/ready.json` currently reports workspace waiting with `fleet-building`. Its previous exit-1 tail reports the missing export in a source snapshot and notes 18 files changed on the live tree during that run. That historical failure does not establish that the current live owner lacks the export, and the current waiting record does not establish workspace readiness.

A lightweight dynamic import of the current server module also passed without starting a server, resolving its static import chain.
