# PDF WebAssembly Compiler Memory

The current editor and viewer shards reached about 1,616 to 1,647 MB RSS against Warden’s 1,536 MB per-process ceiling. The 1.4 shard also exceeded the ceiling. The 1.7 assembly crate closes seven distinct `VcsArtifactApp<EditorApp<E>>` types under one concrete dispatch enum. The component entrypoint then instantiates `PluginRuntime<ThatEnum>` with the owned command ABI and generated actor exports. Identify the killed package by its rustc crate name because these are separate compiler invocations.

A component split bounds the number of owner futures and the runtime instantiation that each crate compiles. The existing component registration, per-component descriptors and manifest app lists already carry the routing boundary. Repartitioning the existing dialects preserves the app definitions and derives each component descriptor through its ordinary builder. Every staged file and receipt has to reflect the same component partition.

If the library assembly is the only rejected crate, an alternate boundary is an out-of-line concrete owner per dialect consumed by the dispatch enum. The shared editor factory currently constructs its typed owner inline through the generic builder method, so a deep factory needs its own concrete boundary as well. Although the dispatcher emits no inline attribute, combining all seven opaque async branches still requires their layouts. The 1.7 viewers share snapshot and configuration carriers while retaining different command enums and dialects. A single runtime owner that borrows a runtime-selected command contract would need new schema and conformance work.

The pinned Rust toolchain exposes `-Z time-passes` for per-phase RSS and `-Z no-parallel-backend` to serialize LLVM with the existing codegen-unit count. Applying both to just the rejected compilation can identify whether the excess is in LLVM or earlier trait, async-layout and monomorphization work. The ceiling and production flags are unchanged by this audit.

## Sources

- [1.7 editor runtime assembly](/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors/🦀️.rs)
- [1.7 editor component entrypoint](/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors/🧩️component/🦀️.rs)
- [Editor factory construction](/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🦀️.rs)
- [Typed reactor export macro](/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📣️macros/⚛️wp4-reactor/🦀️.rs)
