# Surface browser build imports

The managed release Surface WebAssembly build finished native dependency admission and compiled through to the paint crate. Its retained Cargo fingerprint at 04:54:43 UTC has eight compiler errors (read in run `20261227T045942940Z-65587-090led`). One live-stroke consumer still imported the canvas raster type through the gesture parent after that parent stopped importing it. Seven paint consumers lost access to the layer pixel buffer key during the same owner split.

The live-stroke consumer now imports the canvas raster type directly. The paint root imports the existing key function from the paint model crate so its child modules use the same canonical spelling and implementation. No paint algorithm or key format changed. These two source edits landed in run `20261227T050023947Z-66745-h58a9e`.

The retry is the same `repo dev browser-tools surface` release command with diagnostic output in the ticket generated directory. It was still at initial memory and attachment admission when the two imports were corrected. The next actual compiler result is pending.
