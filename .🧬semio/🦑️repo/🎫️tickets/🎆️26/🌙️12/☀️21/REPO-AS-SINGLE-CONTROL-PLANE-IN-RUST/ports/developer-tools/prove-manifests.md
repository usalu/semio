# 🧾️ prove-manifests.sh, 22 Dec, ended 17:34

Steps up to turn 12 on an own clone, then `cargo metadata --locked --offline`.

```
- turn 0a (a6d49) `developer-tools/rest-of-gate.py --typescript`: FAILED
- turn 1 (a530) `install-flight/turn.patch`: FAILED
- turn 1d (a45311) `analyze-outcome/turn-1d.patch`: FAILED
- turn 12 (a6d49) `developer-tools/wire.py`: applied
- turn 12 (a6d49) `developer-tools/retire.py`: applied
- turn 12 (a6d49) `developer-tools/root-tools.py`: applied
- turn 12 (a6d49) `developer-tools/rest-of-gate.py`: applied
changed files: 508; files that do not parse at the end: 0
== cargo metadata --locked --offline
exit 101
error: failed to load manifest for workspace member `/private/tmp/claude-501/s/021920679700/scratchpad/dt-reh/work/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health/🔌️ports/📦️packages/🦀️rust`
referenced by workspace at `/private/tmp/claude-501/s/021920679700/scratchpad/dt-reh/work/Cargo.toml`

Caused by:
  failed to read `/private/tmp/claude-501/s/021920679700/scratchpad/dt-reh/work/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health/🔌️ports/📦️packages/🦀️rust/Cargo.toml`

Caused by:
  No such file or directory (os error 2)
```

## Follow-up on the same copy (compile-health member line left out, `load-workspace.sh`)

- `cargo metadata --no-deps --offline`: exit 0, 1016 members, `semio-framework-repo-developer-tools` among them.
- `cargo update --workspace --locked --offline`: exit 101. In the rehearsed tree 10+ manifests name `semio-framework-repo-outcome` with `../../../../⌨️cli/🚥️outcome/…` where the crate sits in `🔨️modules/⌨️cli/🚥️outcome` (first: `📡️events/📦️packages/🦀️rust/Cargo.toml:20`, one `../` too many). In the live tree only `🏗️build/⌨️command/🛂️admission` names it, correctly. None of my three turn-12 scripts contains the name.
- `🏗️build/🏥️compile-health/🔌️ports/📦️packages/🦀️rust` exists in the live tree as an empty folder; `ports/admin-commands/wiring-4-planning.patch` (turn 9) adds it as a member.
