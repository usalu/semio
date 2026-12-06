# Mounted WGPU Exact Cut

The mounted acceptance owner accepts `--wgpu-only --wgpu-source-cut=<64 lowercase hexadecimal digest>` and forwards the exact digest to the canonical WGPU command. The existing bare option still requests a fresh cut; omitting the option still requests live source. Duplicate, malformed, uppercase and non-WGPU cut requests fail before launch.

The owner requires the prepared source record to name the requested digest before running its existing canonical watcher. The watcher independently checks the held roster, exact source and renderer paths, activation receipt, published renderer bytes, listener ancestry and served bytes. The digest is selection data; the canonical source-cut owner still issues and validates actual custody.

Language-neutral fixture cases passed schema validation and a SQLite oracle. The mounted policy and WGPU identity suites passed 13 tests and 56 assertions; the runner parsed successfully. No application build or launch was started or stopped.


## Retained cut admission

A mounted WGPU launch with an exact digest requests a new prepared owner. It does not borrow the React owner’s capability. Its fresh held Cargo preparation includes the WGPU renderer, descriptor emitter and boot components. The request checks the held preparation’s lock, inputs, observations and recipes against the selected digest. At the 09:24 UTC checkpoint, the WGPU renderer manifest and shared Cargo configuration matched the current React cut. The live root workspace manifest and lock had changed. If that WGPU preparation carries the current lock, it will refuse exact reuse of the older cut. A new prepared cut is available through the existing bare flag when a current live workspace can be captured.
