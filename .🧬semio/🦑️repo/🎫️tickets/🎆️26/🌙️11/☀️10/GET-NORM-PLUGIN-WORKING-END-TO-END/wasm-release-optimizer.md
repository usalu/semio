# Release WebAssembly Optimizer

The component browser release used Binaryen `-Oz` on every extracted core. The 226,991,852-byte Materials core caused the warden to stop that pass at about 9,848 MiB. The stage cache keys already include the input digest, Binaryen binary and version, and exact argument sequence. Model publication is an independent stage but in the failed run was canceled when the optimizer failed first.

The authored policy now selects the existing full size optimization for cores at or below 128 MiB. Larger cores use Binaryen metadata stripping and all existing feature flags, retaining Binaryen validation. The same selection supplies synchronous and asynchronous invocation, stage cache keys, and fleet arguments. A managed metadata-only measurement on the actual retained Materials core completed in 22.642 seconds with 3,485,581,312 bytes peak RSS and 214,850,526 output bytes. This is measured evidence for that input, not a universal memory bound.

The focused neutral suite passed two tests and 20 assertions: Ajv validates the schema-backed boundary vectors, SQLite independently selects the cutoff, and the Binaryen JavaScript library and WebAssembly validate a small metadata-stripped module. No heavy build was started by this investigation.
