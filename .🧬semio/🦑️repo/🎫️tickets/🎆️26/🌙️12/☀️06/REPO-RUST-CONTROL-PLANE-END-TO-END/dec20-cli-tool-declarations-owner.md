# Native CLI tool-declarations ownership

The CLI now imports the existing `semio-framework-repo-cli-tool-declarations` crate at its native verification entry. The entry previously compiled the same source directly with a path module, even though its owner was already a workspace member. The CLI manifest and lock each gained one edge to that owner. The owner manifest and source still have their original dependencies on Serde and serde_json, with no route back to the CLI. The entry keeps its existing scanner and rules imports, repository discovery, cancellation, progress and reporting.

The Darwin closure lost 1,132 authored lines. The removed source is the declarations root (298), extraction (317), document (290), scanner command (153), and shared laws ordered JSON reader (73). Replacing the two-line mount with one import accounts for the remaining line. The owner compiles those same 1,131 authored lines in its own existing unit. Its language-neutral fixture corpus, Ajv schema validation and Python comparison already live under the domain owner's test folder. The CLI-specific routing remains at the entry. This avoids compiling the declarations implementation again with the CLI harness. No timing improvement was measured.

| Target cfg | CLI library test before | CLI library test after | Headroom after estimated generated lines |
| --- | ---: | ---: | ---: |
| Darwin arm64 | 20,642 | 19,510 | 329 |
| Linux x64 | 20,595 | 19,463 | 376 |
| Windows x64 | 20,341 | 19,209 | 630 |

The cross-platform comparison uses the actual cfg-aware Limits counter with an in-memory preview of the same single import. Headroom reserves the separately estimated 161 generated CLI lines. The post-edit native CLI scoped strict command confirmed the Darwin count of 19,510 with zero over-limit findings. Strict mode exited 1 because the source unit and the wasm32 memory estimate remain near their respective limits. The declarations owner's scoped strict command exited 0 with no near or over findings.

Locked offline Cargo metadata with `--no-deps` passed through the admitted Repo launcher. A separate TOML check confirmed the CLI dependency path, existing workspace member, package identities, and matching direct edges in Cargo.lock. A full metadata request through the light tool path was refused by the compiler ingress, which requires the owned Cargo launcher. No Rust build was started for this change. The initialized Cargo check predates this dependency edit, so the exact linked native verification route awaits the next admitted Cargo invocation.

Reinstall flight and diagnostics account for another 1,769 active Darwin lines, with 436 lines in the flight test file. An isolated reinstall unit would also shrink the CLI but would require changing its checkout, generation and command-word wiring. Doctor command and probe tests add hundreds of lines, yet their current command and probes import CLI ports. The declarations crate provides the ownership boundary without either refactor.
