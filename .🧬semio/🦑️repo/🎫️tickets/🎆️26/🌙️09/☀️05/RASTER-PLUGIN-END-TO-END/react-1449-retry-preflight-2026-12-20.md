# Raster React 1449 Retry Preflight

After the live compiler fix, the supported canonical retry identified is the existing command: `repo ./📜️script.ts dev playground raster react prototype`. A new source cut is needed to include the corrected source. No supported route was found to inject that correction into the frozen 1449 cut.

The React prototype uses per-component boot passes. The normal pass implementation checks missing components before building them, while an explicit fresh lane forces its host pass. Existing compiler/unit caches and published tools may be reused when their owning receipt and source identity permit; this audit did not establish that a specific artifact will be reused. Serve-existing targets an already published result and cannot establish acceptance of the corrected source. No parallel build was started.

Evidence: playground owner lines 686–690; component passes owner lines 2–17; playground request parser lines 10–32.
