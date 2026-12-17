# Native protobuf twin harness

`protobuf-native-harness.rs` includes the exact current production JSON, model, type-render and protobuf Rust sources by relative path, so their embedded enum-number and field-number tests and neutral fixtures run without a Cargo dependency graph or source copies. It is an isolated test input, not a production source change.

The repository-managed compile run `20261213T191411752Z-29041-70dpu9` is waiting for capacity: the tool admission requests 3,584 MB and the active Play producer is using the available memory. No native test verdict is available yet. The binary output is directed to this ticket’s `🗑️generated` folder. No admission override was used.

The initial generic Cargo reservation expired without starting the compile. The standalone harness needed no Cargo dependency graph. A managed explicit 768 MB reservation compiled the production Rust modules in `20261213T192043548Z-34688-c4g4e7`. A separate 256 MB grant ran both embedded tests in `20261213T192101106Z-35081-9jl9a8`. Both passed, with no ignored tests. The generated test binary was cleaned after verification and the harness source remains.
