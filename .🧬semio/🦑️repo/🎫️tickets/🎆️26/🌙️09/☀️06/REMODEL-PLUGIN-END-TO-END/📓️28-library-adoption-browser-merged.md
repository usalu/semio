# Library adoption after the shared-source merge

The existing mounted DocumentLibrary duplicate fixture passed in managed Chromium and WebKit. It uses the actual DocumentLibrary, browser Library, IndexedDB record store and blob cache. During a controlled copy, the provisional holder existed; cancellation removed it and the provisional row while preserving source bytes and the source blob. A subsequent completed copy committed a distinct archive and retained its matching blob reference.

The native actor is a declared test double with a seven-byte source, so this verifies browser Library duplicate adoption and cancellation only. It does not exercise the native Remodel actor, the folder-capture worker, the imported-archive handoff, or large copies. The browser runner now supports selecting WebKit using `SEMIO_DUPLICATE_BROWSER=webkit` and reports the selected engine.
