# Angular tessellation diagnostic core

The retained prototype geometry-solids rlib's uniquely named `extrude_between_faces` body has a unique normalized padded-LEB match to core function 514176, payload offset 166058066, length 4299. The original core SHA-256 is `ec2353293fef91b9cd19ce4935b44d2c04353ce2f30bf65eab0cc2bef23be33e`.

Disassembly identifies `local.get 5` (the positive axis-length parameter) at `0x9e5da1d`, `local.get 21` (maximum absolute curve sweep), and `f64.mul` at `0x9e5da21`, followed by chord-step division, ceiling and clamping. The earlier `local.get 5` at `0x9e5da09` remains as the numerator in `axis_length / cells`. `bim-wasm-angular-probe.py` verifies the original hash and exact original instruction bytes before replacing the two bytes of the second axis-length load and the multiplication byte with three nop opcodes, preserving the correct single-f64 stack shape, byte lengths and all function indices.

Output `🗑️generated/bim-profiled-core-angular-fixed.wasm` has SHA-256 `96aebe392af2cee785486c4d535151c068c55bc4cbe78c82939f3ab0b3205d15`. LLVM disassembly confirms the intended changed instructions. This is diagnostic only; it has not been browser-run or subjected to a full WASM validator, and it is not the rebuilt or attested product artifact. Other original semantics remain byte-for-byte unchanged.
