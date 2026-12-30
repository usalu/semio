# Release execution and native-transpile receipt

The Dec 29 canonical run `20261229T121723812Z-2779-6f621j` verified a plan of 31 stale tasks and reached Nx execution. The earlier Vitest source closure failure did not recur. Both the canvas compiler fonts and browser support shim were published to the original checkout's product cache, but their shared publisher attempted to record them relative to the held source root. The strict receipt observer refused both paths. Release validation also reported 67 stale component descriptor channels. These are separate execution failures.

The native-transpile release-tool records its executable separately from shared artifact publication. Its old receipt path likewise used the held root. The new path derives the machine location from the issued native caller, after checking the invocation and checkout, then uses that location for both the directory and its executable. The declared receipt destination and digest checks are still provided by the existing store recorder.

The language-neutral held and live cases compare receipt ownership with an independent SQLite choice and verify the actual function's receipt calls. The held case failed on the old directory containment check in `20261229T140133507Z-31096-ndk3k7`. The updated case and existing native-transpile suites passed seven tests and 86 assertions in `20261229T140218790Z-35962-k5y4su`. These tests exercise receipt routing within the producer and do not compile the native tool or build the Pages artifact.

See the [canonical capture](canonical-release-1220.md), [shared artifact publisher](canvas-receipt.md), and [descriptor check](DESCRIPTOR-CHECK.md).

The actual native-transpile script and its receipt entrypoint imported successfully in `20261229T140453164Z-51041-vioo60`.
