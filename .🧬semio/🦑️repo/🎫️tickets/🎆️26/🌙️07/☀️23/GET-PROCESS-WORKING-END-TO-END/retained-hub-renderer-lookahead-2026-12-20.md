# Retained Hub And Renderer Lookahead

The active matrix source cut observed at 04:18 was `/Users/ueli/.l/3f08/c/348385ba6281`, with overlay `/Users/ueli/.l/3f08/o-0df8b00a7b34`. Its stage calls the actual `DevLocalHubScript.withRetainedSession` prototype, imports the fixed browser entry after checking sealed bytes, and then holds the renderer child under its issued control. The required browser contract constants and exported runner are present in this cut, as are the Hub owner and renderer entry.

A read-only recursive relative-import scan from stage, Hub owner, browser helper, and renderer entry examined 4,384 files. It reported template strings and optional Storybook paths, not a confirmed missing import in the retained route. This simple textual scan does not resolve package exports or prove execution.

The renderer parent checks the child hello and readiness digest, races callback work against terminal exit and cancellation, signals cancellation to the callback, sends the finish frame, and requires a clean child exit. Hub session settlement requests graceful stop and awaits child completion; browser code closes its browser in `finally`. These are source observations, not live verification of cancellation timing.

Cargo compiler diagnostics are written to `<buildDirectory>/semio-cargo-logs/<capture basename>.log`; failure replays bounded diagnostics to the matrix stderr and retains the complete log. The active matrix cut was identified in `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/q4817ee/semio-cargo-logs/cargo-artifacts-bbYz4L.log`. At inspection it contained no lines beginning `error:` and was compiling. The separate `qd37242` lane was compiling snapshot `381a74faceac`, so its log must not be attributed to this matrix.
