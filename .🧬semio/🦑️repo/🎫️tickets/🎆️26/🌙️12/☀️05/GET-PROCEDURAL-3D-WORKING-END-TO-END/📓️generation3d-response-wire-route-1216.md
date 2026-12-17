# Generation 3D response-wire native target

The editor’s response-wire test file lives in a repository-standard tests folder outside Cargo’s conventional discovery path. The editor manifest now registers it as `response-wire` with its existing dev dependencies. The target runs the typed versus borrowed encoding comparison and the test that drives a 3,000-triangle response through the actual original producer, checking its bytes and paid receipts. The response bound is 8 MiB and the fixture requires more than 64 KiB.

Launch the target when the native repo installer is ready.

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml" --test response-wire
```
