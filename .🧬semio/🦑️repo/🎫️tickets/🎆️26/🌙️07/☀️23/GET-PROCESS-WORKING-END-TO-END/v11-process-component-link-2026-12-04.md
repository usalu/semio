# V11 Process component link

The locked Process Cargo command completed in 80 minutes 25 seconds. The live final rustc invoked a cdylib for `wasm32-wasip2` with the exact held digest `sha256:9ebbc867698ea213af42c66b38fded07328ce57b11cd14dc07705cca4c45293b` and single-threaded linker flags. Monitoring observed the final crate launch around 17:22:24 CET and both `wasm-component-ld` and its `rust-lld` child active at 17:26:02 CET. The isolated WASM mtime was 17:26:05.790 CET. These observations bound the final crate's elapsed time to approximately 3 minutes 42 seconds and put the observed linker subprocess lifetime at approximately 25 seconds.

The artifact remained unchanged during hashing. It has a WebAssembly component header, is 296,631,767 bytes, and has SHA-256 `f26166aa2cafe74eef901661871c66554ca4927c765682391ec1b8921d75aa7d`. Its build-start marker contains the exact held digest and the dep-info was written after the WASM. The independent Process-only check resolved all 10,852 distinct dep-info path entries before normalization physically inside the held snapshot, with no missing paths, live-checkout aliases, or escaped prerequisites. The full five-component content proof runs after all five builds.

The publisher advanced to the Robotic build under its own managed command. Wood, Concrete and Metal follow. Publication and browser verification remain gated on the five-component content proof and predecessor custody receipts.

Robotic was admitted at about 17:34 CET with 2,560 MB and one CPU. Its live Cargo log reached 110 package starts. V10 Robotic logged 570 starts and finished in 36 minutes 4 seconds. The historical wall time is a comparator for the whole command.
