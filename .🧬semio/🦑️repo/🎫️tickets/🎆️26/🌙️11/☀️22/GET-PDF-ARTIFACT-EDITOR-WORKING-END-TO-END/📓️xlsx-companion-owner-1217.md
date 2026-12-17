# XLSX Companion Owner Check

The running immutable cut dabad46 reports E0433 from the revision source compiled as part of the commands package. The live commands root no longer includes that source. The live dedicated anchor-revision package declares the commands dependency, and the active XLSX editor and fixture callers use the solution in reference-work, which also declares its direct commands dependency. The old self-qualification becomes a correct external import after that ownership move.

Independent inspection of 611 live XLSX Rust files and Cargo manifests found no remaining commands-qualified anchor revision use. The attempted live self-import change was reverted after this structure was confirmed. Nothing in that temporary attempt should remain in production. The exact old graph’s failed crate blocks 13 units in the Stdio companion only. The unaffected PDF root continues. A new exact cut still needs to verify the live package layout in Cargo.
