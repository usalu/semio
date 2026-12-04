# Live Tool Inventory Regression

The public gate selects a private `Répo test` checkout from a separate caller directory. It uses both native `--repo` spellings, requests English and German explicitly, and changes only the two displayed `repo` tool summaries. It exercises valid original and changed JSON, a summary with the wrong type, malformed JSON, and a missing registry. Invalid and missing requests cover both text and JSON. The fixture leaves the authored checkout and install untouched.

## Installed Release

The stable dispatcher and immutable installed generation reproduced the same 14 failures in 16 checks. The unchanged baselines passed. Both valid changed requests returned the original compiled summary. Every invalid and missing request returned exit status 0 with an inventory. The immutable executable had SHA-256 `20a7ecafbe841b55d8093e1a4e68397ae10daade872a282b49a639d502f7385b` in generation `45a01f1ad1e33f4d9eb48ef6c03553895058ff5758fda004835372a53f576662`.

## Corrected Source

All 16 checks passed against the focused Rust executable with SHA-256 `d6e5925c12e9055144c3518ff4faf174c14cbe72553e4705853dcb114f6c9240`. It calls the production `show_fast_tools_list` with the production selector, workspace canonicalization, language resolution, bounded filesystem reader and registry validator. It omits the independently mounted tool execution module. All twelve malformed, wrong-type and missing calls returned status 2 without emitting inventory. Ajv independently accepted both valid registry variants and rejected the wrong-type summary. The focused result precedes integrated release compilation and activation.

## Repeat

```sh
repo --lang=en tools exec --light python -- "$T/verify-live-tool-inventory.py" /absolute/path/to/repo
```

The gate returns nonzero on any failed assertion. On the frozen installed dispatcher, Python routing through `repo` itself refused initialization, so the baseline and focused gate used the host Python directly while all inventory calls continued through the named public executable. To compile only the focused route, invoke `build-live-tool-inventory.py` with the pinned `rustc` path and the cached Cargo release `deps` directory. Run the same gate against its emitted executable.
