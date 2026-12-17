# JSON declaration ownership

The six files from `live-gate-declaration-findings.md` emitted seven sites before the changes. The same targeted TypeScript scanner emitted six afterward. The Stage schema no longer reads as an executable declaration. The Node addon schema still reports its explicit standalone compiler.

| Prior finding | Authored value and actual owner | Result |
| --- | --- | --- |
| Node native schema, line 101 | `Protocol.const.compiler.program` selected a host Rust compiler for the addon builder. The registry assigns `rustc` to Cargo's Rust provider and the addon previously reached `spawnSync` directly. | Managed cold builds use the registered gate. The standalone fallback remains visible to the declaration scanner. |
| Cargo request schema, line 36 | `Configuration.const.command` names the Cargo ingress. The reported line is the first identical text in `Policy.properties.command.const`; that public literal constrains the request schema. The CLI Cargo ingress owns process preparation, and searches for reads of the configuration field found no call site that spawns it. | Protocol metadata retained. |
| Stage-run schema, line 15 | The value formerly called `Cargo.const.program` filled argv[0] after the selected Repo launcher. The first matching text is an earlier command list entry. | Renamed to `repoVerb` in the schema and the single TypeScript consumer. Actual live and cold argv still start with `cargo`. |
| Unit execution schema, line 19 | `Python.const.command` identifies the Python compiler for unit validation. The Python registry owns `python3`, and the plan runner prepares it via `prepare_inherited_tool` for identification and `prepare_light_probe` with the verified program for the unit. | Engine contract retained. |
| Unit execution schema, line 23 | `Python.const.argv` describes the accepted `python3 -m py_compile` plan. It reaches the same prepared Python provider. | Engine contract retained. |
| TeX execution schema, line 6 | `Rules.const.command` selects `tectonic` in the unit contract. The plan runner's `registered_tex` obtains and validates the Tectonic provider, then calls `registered_compiler` through `repo tools exec --capture-tool-v1`. | Engine contract retained. |
| .NET execution schema, line 6 | `Rules.const.command` selects `dotnet` in the unit contract. The plan runner uses `registered_compiler` through the same captured Repo tool ingress. | Engine contract retained. |

## Addon compiler custody

The capacity-tracked managed argv is `repo tools exec rustc -- <compiler arguments>`. The addon checks the inherited owning launcher, the designated Repo binary, then the native executable on the host search path. The Windows search uses case-insensitive environment names, native separators, and `repo.exe`; Unix checks executable permission. An inherited designation keeps authority even when that binary fails to run. The same selected executable and arguments are retained across the existing macOS license retry. Cache hits remain lazy. A standalone addon with no Repo executable or designation can still locate its bootstrap compiler through the existing explicit override, PATH, or Cargo home.

Preparation delegates Rust availability to the managed gate and continues to report local linker prerequisites. The source/compiler argument identity and addon cache paths are unchanged. No declaration-law exceptions or new dependencies were introduced.

## Verification

- Exact post-change declaration scan reports six findings across the original six paths, removing only the Stage row. Run `20261216T052453786Z-17786-dc0tze`.
- The real Stage Cargo branch emitted the expected live and cold Repo argv. Run `20261216T051912483Z-6410-551bkb`.
- The shared TypeScript JSON law fixture, including the paired internal verb and actual compiler program cases, passed. Run `20261216T051912504Z-6412-zh4yg4`. The independent Python declaration oracle reported zero failures. Run `20261216T052144085Z-11517-qf3gl4`.
- Seven neutral compiler-route rows matched Python's standard path implementation. Run `20261216T052420628Z-16225-vrys6j`. The production TypeScript fixture exercised those same rows, managed refusal without fallback, and prebuild prerequisites. Four tests and 36 assertions passed. Run `20261216T052420635Z-16224-jsivzj`.
- The wider addon and prebuild regression set passed 21 tests and 185 assertions, including managed and standalone macOS retry argv. Run `20261216T053201786Z-32909-zzzy9a`.
- The real Darwin arm64 managed run built and published an addon in a disposable ticket cache through the discovered Repo launcher. The second ensure reused the same file with one total process. The wrapper rejects any standalone compiler lookup. Run `20261216T052437910Z-17121-6016rf`. The private cache was removed afterward.
- Exact Rust policy, extractor and scan source passed two focused tests against 34 command cases, 13 path cases, 12 independently extracted file cases and 21 native file cases. Run `20261216T052827506Z-27091-jh7fj8`.
- Focused diff check passed. Run `20261216T052512606Z-19684-bblb6m`.
