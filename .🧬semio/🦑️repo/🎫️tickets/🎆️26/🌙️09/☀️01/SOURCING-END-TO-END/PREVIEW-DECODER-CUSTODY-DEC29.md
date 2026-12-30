# Exact preview decoder assets

The release verifier already checked the eight declared decoder output paths and rejected invalid WebAssembly. A syntactically valid replacement JavaScript file or a different valid Wasm module still passed. Either could remove support for compressed models from a release whose manifest was otherwise consistent.

The verifier now also compares each of the five source-backed Draco and Basis files with its exact authored input. Generated Meshopt, Draco and KTX2 facade chunks still pass through the existing unique output checks. This closes the release gate around the opaque decoder-byte contract used by the packer and publisher.

The release inventory fixture accepted all eight valid emitted paths and refused the JavaScript substitution, a valid wrong Wasm module, and a corrupt Wasm module. JavaScript and WebAssembly engines independently accepted the first two substitutions as syntactically valid before the custody check refused them. The real-browser model rendering gate still requires the fresh exact candidate.
