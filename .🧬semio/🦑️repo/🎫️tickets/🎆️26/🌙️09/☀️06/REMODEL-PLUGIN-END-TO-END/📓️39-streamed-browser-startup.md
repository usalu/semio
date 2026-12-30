# Streamed browser startup with the memory grant

The installed worker buffers an entire decompressed WebAssembly core before applying its device memory grant and compiling it. The live framework already has a streaming memory-section rewriter. The release trial substitutes that rewriter in the installed worker's compile callback and preserves its activation interface, packed loader and device ceilings.

The loopback Chromium probe ran each worker three times on the same core. The first buffered run took 4,874 ms. Later buffered runs took 1,236 and 1,354 ms. The streamed runs took 1,198, 1,248 and 1,272 ms, with zero browser errors. The shared process makes the first result sensitive to warm-up, so these numbers establish functional startup and a similar warm range. The streaming callback removes the full-core JavaScript buffer by construction. The probe did not measure resident memory.

The grant test suite passed all seven tests. A module fragmented at every byte still compiled through WebAssembly's native streaming API and refused memory growth past the exact grant. A declared minimum above the grant cancelled the upstream input before it asked for the unread payload. Neither route left the input stream locked.

The selective staging script validated the existing release pin. It applies the worker change and the live Viewer Photos control without replacing the worker activation protocol. The subsequent release candidate still needs packaged browser verification and installation.

The buffered worker's managed WebKit page crashed before the app-ready marker at 1,548 ms when the test performed no file operation. The same installed core reached the app-ready marker with the streamed worker at 2,842 ms, with a working File menu and zero browser errors. This isolates an improvement to the streaming route in the controlled trial. An actual Pages repack using the same Remodel core is pending a full saved-archive journey.

The direct streamed Pages candidate still crashed before app readiness at 1,828 ms in managed WebKit. Local WebKit logs from the earlier test recorded memory pressure in WebContent. The exact core compiled in an isolated WebKit page in 455 ms, with 78 imports and 109 exports. Together these observations keep the shell startup sequence and concurrent memory use in scope. The isolated streamed startup success did not reproduce across the full Pages test, so the buffered Chromium-verified checkout remains installed.

The component-only repack proof produced the same 1,207 audited public files with zero findings. Its only changed file was the regenerated worker. The proof reused the verified shell and applied the ordinary component copier, gzip packing and Pages publisher to the same component. This recovers the normal release outputs without a repeat Vite compilation on a memory-constrained host.

The final candidate with the streamed worker passed the complete managed WebKit archive and Model journey. The installed Pages copy repeated the result in 23.38 seconds with zero browser errors. Both runs started after native compilation and packing finished. The earlier failed buffered and streamed controls ran under different host conditions. The observations establish a working install on this host and leave the exact cause of the earlier WebKit process exits unresolved.
