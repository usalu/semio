# Native Retained Release Transaction

The native retained release transaction is mounted after signed install source cut `b675edd40fe3` was frozen. It is an opt-in native Cargo mode. Current application fallback and the already-frozen release have no new caller. The previous single-phase ingress remains available.

```text
repo --repo <original> cargo --store=isolated --configuration=release \
  --source-root <retained-root> --source-digest <full-expected-digest> \
  --release-transaction --hold -- build --locked --bins \
  --manifest-path <held-repo-cli-manifest>
```

The mode requires the existing hold handshake and allocates its own capture under isolated scratch. It refuses `--capture` in this mode. The successful hold points to `release.json` owned by the native launcher.

## Command admission

A closed transaction selects an isolated release invocation with the paired original workspace, exact retained root and full expected generation digest. It requires the fixed Repo CLI manifest, one locked build target selection for both executables and an owned capture/hold consumer. The check is derived from the exact admitted build arguments by selecting `check` and adding `--lib` to `--bins`. Both retain the same release profile, manifest, frozen root, lock, Cargo configuration, toolchain and environment. Conflicting selectors, unlocked forms, hand-authored alternate commands and extra operands are refused at request admission. The existing `RetainedSourceOwner` reopens the physical generation and verifies the compiler inputs. A readonly release preflight cannot bootstrap missing inputs.

## One paid native owner

Resolve the Cargo command with the existing `prepare_owned_cargo` tool registry path. Size the native booking to the build selection, and invoke `ToolAdmission::run_scoped_with_cancellation` once. That owner provides a `CommandScope` which checks the same booking before and after the callback, and whose `run_configured_observed` validates the booking before each child and settles the observed tree. The tool verification route already exercises this scope. The native transaction must not call `try_light_exec` twice, which would take separate grants.

Create one existing isolated `Scratch` and one native `Launch` for the whole callback. Apply the existing Cargo toolchain environment and the same jobserver, broker and scratch directories to both children. Limit the pool to the paid count and reject missing, stale or mismatched bookings. Recheck retained files before each child and once after each settled child. A failed, cancelled or changed check ends the same transaction before building. Only the build's actual admitted child attaches an output capture reader.

- [Existing multi-child command scope](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs:333)
- [Live reservation around each configured child](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧒️child/🦀️.rs:157)
- [Registered Cargo resolution](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs:274)
- [Exact retained-file phase recheck](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔖️attempt/🦀️.rs:42)

## Capture and settlement

- [Native release transaction and bounded capture](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🤝️release/🦀️.rs)
- [Authored capture schema](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json)


Finish the existing compiler-message observer only for a successful, fully settled build. Require one exact `repo` and one exact `repo-dispatch` executable message for the retained manifest, with direct physical regular files confined to the owned isolated target. Verify both with bounded streaming file observations. Emit a typed transaction capture with the source/lock/configuration/toolchain identities and exact two artifact paths, byte counts and digests. The closed document is `version:1`, `kind:"retained-release"`, `sourceRoot`, `sourceDigest`, `lock`, `configuration`, `toolchain` and ordered `artifacts` for the frontend and dispatcher. Each artifact row has `name`, `path`, `sha256` and `bytes`. Physical output observation is capped at 256 MiB per artifact and rechecks both artifact stamps before publishing the file. The caller stages while stdin holds scratch, then compares the actual process terminal before signing or publishing. A failed or rejected transaction emits no successful hold or capture. The capture must stay distinct from the existing complete invocation provenance receipt. That receipt currently asks Cargo/rustc for a post-build graph and uses a whole-file read for artifact SHA-256. A compact exact capture avoids both redundant work and an avoidable allocation of the full frontend bytes.

- [Existing successful Cargo message observer](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/📸️capture/🦀️.rs:85)
- [Existing whole-file receipt hashing](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🧾️receipts/🦀️.rs:339)
- [Existing isolated hold](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:683)

Neutral fixtures should exercise the actual phase sequence with a fake scope and separately validate canonical artifact observations. A successful row contains one booking, one scratch, one FIFO, check then build then capture and hold. Check refusal, revoked/mismatched grant, changed source or lock, cancellation before or after either child, malformed or incomplete build stream, duplicate executable, foreign target/manifest and partial capture rows never publish a successful hold. The independent oracle can use standard-library state transitions, path checks and streaming hashes. A current qualified native frontend must advertise the complete contract before any fallback checks or staging are routed to it.

Gated rustfmt parsed all nine changed Rust modules and test files. The independent Python oracles passed 19 request, seven physical-input, six phase-order and five artifact-origin vectors. The closed capture schema passed five direct validation vectors. Rust typechecking, Cargo, signed activation and native execution were not run for this change. The existing immutable checkout contract covers the held generation, while the transaction directly rechecks only the physical manifest, root manifest, lock, configuration and toolchain descriptor between phases. It does not rescan the entire checkout.
