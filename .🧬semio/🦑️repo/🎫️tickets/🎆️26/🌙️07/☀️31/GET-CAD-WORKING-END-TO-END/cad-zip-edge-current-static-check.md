# ZIP Dependency Edge: Current Static Check

The current ZIP artifact root manifest contains no normal or dev dependency named `semio-s-artifact-stdio-zip-tests`. A read-only TOML parse of every `Cargo.lock` under `✏️s`, `🌎️hub`, and `🧰️framework` found exactly 63 containing the ZIP root package; all 63 omit its former ZIP-tests dependency, and none retain it. This matches the earlier 63-lock affected census. Cache, generated output, Git internals, node_modules and target directories were excluded.

The standalone ZIP-tests package manifest still declares the exact package name and its declared Rust library path exists. The ZIP workspace explicitly lists its package directory as a member and does not list it in exclusions. The ZIP workspace lock retains a ZIP-tests package entry, while the CAD and Hub locks no longer contain it. These are consistent with workspace membership and the removed production edge; they do not prove a Cargo resolve or a test run.

No Cargo command, build, source edit, or lock regeneration was performed in this check. The actual component and test verdicts remain separate.
