# Raster Build Ingress

The Raster workspace manifest is `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`. The native workspace test through `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path <manifest> --workspace` was refused before compilation with `stale-binary-contract`: the installed repo does not match the checkout Cargo contract. The prescribed recovery is `repo run repo-mcp:install`. The self-reinstall log recorded an exit 75 on 2026-12-20 02:07 UTC because insufficient free memory prevented admission; it did not queue. An older installation attempt recorded a captured resolution failure.

`repo fleet run cargo check --on=any` returned `no cut`, so no fleet worker accepted the operation. `repo show projects --graph-policy=current` also refused native graph admission. No compiler diagnostics or test verdicts were produced. Retry the workspace suite after the repo installation succeeds, including the reserved-import tests.

The supported fallback `repo tools exec cargo -- test --manifest-path <manifest> --workspace` admitted Cargo but failed at `rustc -vV`: the compiler ingress requires the authenticated `repo cargo` launcher and enforcing store. No tests ran. A subsequent `repo run repo-mcp:install` was started after the failed automatic attempt.

The MCP installation request compiled repository crates but timed out after 300 seconds and cancelled its build. A CLI retry avoided that timeout and failed on snapshot f09a251a53bf because `semio-framework-replica-engine-authority` has no Cargo manifest; its authority path is also absent in the live tree. The snapshot additionally lacked a retirement loan manifest that exists in the live tree. These failures precede Raster compilation.

The missing replica authority manifest is part of an incomplete engine split: its Rust source still imports parent-engine items (`super::{mark_sets, never, Replica}`), while the engine manifest also references several absent split crates. Creating a manifest alone would not resolve the closure.

Five local sealed native generations exist under `~/.local/share/semio/repo/g`; the active generation is `41120b42…`. Their metadata has source and recipe hashes but no contract version, so there is no evidence another matches the current contract and no supported selector was found.
