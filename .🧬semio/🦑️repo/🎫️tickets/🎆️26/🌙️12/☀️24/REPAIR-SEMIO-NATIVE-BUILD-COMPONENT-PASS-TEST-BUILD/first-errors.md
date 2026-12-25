# 🩹 First Errors of `semio-native-build-component-pass` (tests)

Workspace `Cargo.toml`, revision `resident-charge-stage-20261224T192017-8a1312`, checked on g1-m20 at 2026-12-24T22:31:45Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-native-storage-metadata -p semio-framework-native-storage-extent -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-status -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions -p semio-framework-agent-sessions-tests -p semio-framework-filesystem-file-claims -p semio-framework-filesystem-folder-watch -p semio-framework-watch-policy -p semio-framework-event-log -p semio-framework-store-gate -p semio-framework-blob-folder -p semio-framework-toml-syntax -p semio-framework-ecma-syntax -p semio-framework-rust-syntax -p semio-framework-pixels-colour -p semio-framework-pixels-adjust -p semio-framework-pixels-gif`

## Error 1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️cargo-pass/🦀️.rs:68)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️cargo-pass/🦀️.rs:68:24
    |
 68 |         let rendered = profile::render(&request, owner, profile::Kind::Repository).map_err(refused)?;
    |                        ^^^^^^^^^^^^^^^-------------------------------------------- argument #4 of type `&[String]` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🦀️.rs:197:8
    |
197 | pub fn render(request: &Request, owner: &str, kind: Kind, compute: &[String]) -> Result<Rendered, String> { render_json(&request.to...
    |        ^^^^^^
help: provide the argument
    |
 68 |         let rendered = profile::render(&request, owner, profile::Kind::Repository, /* &[String] */).map_err(refused)?;
    |                                                                                  +++++++++++++++++
```
