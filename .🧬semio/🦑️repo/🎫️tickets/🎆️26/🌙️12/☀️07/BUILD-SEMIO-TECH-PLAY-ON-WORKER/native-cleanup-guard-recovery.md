# Native Cleanup Guard Recovery

The current native workspace command observes process commands and its injected Tools interface has no process termination capability. This confirms the direct native boundary; it is not an independent audit of every delegated script. The TypeScript guard had reverted to reading a deleted TypeScript command, and the Rust fixture test was missing.

Restored reviewed bytes from worker-dec13-late.zip after checking live SHA-256 preimages. The Rust test was an exact additive suffix: 96d0c89eef7afa5fcb40f7d9ea888434daaa47722c24ce5ba76b5e6ddea4ba76 to 2f5e895f0e23064404451a93525dd558cf2af93308da93b56e3cbab677535294. The obsolete TypeScript guard was 50895a2c968852eee3a8958dc9982f8a2545eae29b1291eac21010a771ad8978, restored to 1610a249c058b708384b74bf8cf5a67e59f64deece28a1c4e15e702209b5b971.

Focused Bun run 20261213T222420585Z-17375-p6cual passed three tests and 24 assertions. No real cleanup, signal, or Rust build was run. The restored native Rust fixture remains to be compiled and executed when release capacity permits.
