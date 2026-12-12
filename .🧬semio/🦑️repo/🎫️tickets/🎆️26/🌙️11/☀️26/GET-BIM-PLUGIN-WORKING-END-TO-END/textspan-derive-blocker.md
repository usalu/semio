# Native descriptor TextSpan derive blocker

Native run `20261210T015028197Z-12709-fshqe4` stopped during descriptor-emitter Cargo compilation in `semio-framework-diagnostic`. Its first error is `⚠️diagnostic/📍️span/🦀️.rs:7`: `#[value(rename_all = "camelCase", deny_unknown_fields)]` disagrees with Serde's `#[serde(rename_all = "camelCase")]`. The full `cargo-artifacts-FVEQ1v.log` has this one independent attribute mismatch; the subsequent NativeReceive E0277/E0599 diagnostics follow because the derive did not emit the TextSpan receiver. A further compiler retry can reveal other independent units, so this is not a full closure guarantee.

Live source, failed cut a123 and browser cut 624 all hash `c4ea6aef552ccd0c0f4666a8ae602e1277a6797768381a42fa2f65cf38026f6c`; the evidence does not establish a replica revert or a compiled working version. The declared controlled TextSpan schema requires `line`, `column`, `length` and `additionalProperties:false`, so the staged `textspan-serde-parity.patch` adds `deny_unknown_fields` to Serde and adds a real Serde extra-field rejection and schema assertion to the existing Rust receiving test. Patch SHA-256 `7293114493a19589fe2db22a9859b88aba626080edc701027a2b9a4c7ccedb2f`; source test baseline `dbe8e63fd48432d916c0fc479e9b8baaec976a283299dba1f81f071d260ee949`. Re-read before any application.

The language-neutral fixture covers canonical, extra and missing fields. `20261210T020042860Z-87662-bth5jf` validated the actual schema with Ajv and independently computed the same cases with SQLite. The real Rust test has not compiled or run; the ordinary file-first route is `repo test-file -- 🧰️framework/🔨️modules/⚠️diagnostic/🧪️tests/🛬️receiving/🦀️.rs` under normal capacity. The legacy uncontrolled handwritten `FromValue` currently ignores unknown fields and has separate number/default behavior; the narrow reported derive correction does not prove parity of that path. No product source, cut or job was changed.

## Live source repair and managed retry

Run `20261210T020127157Z-94301-1uy9bx` applied the exact reviewed two-file change after rechecking both baselines and the previous terminal derive diagnostic. Updated TextSpan source digest is `70a313380f5c5c06796220e90bd4def47d9b284a5d4b2988eb427226e4d33a90`; registered test digest is `d90c9b911c3aabe6d2ddb78c646f16b6d16d270f3ed4a6ada4c79b950824df5d`. The lightweight schema vectors passed before application. The Rust test and actual descriptor build remain to be verified.

Retry `20261210T020157449Z-98473-pgk8p8` confirmed repaired bytes and all four BIM pins before entering the normal 2,048 MiB native planning queue. Its future sealed working cut still requires the same source hash check. It was live but unadmitted in `20261210T020211309Z-2661-vddawq`, alongside the existing browser smoke and Stdio retries.

### Qualified retry source

Managed native request `20261210T020157449Z-98473-pgk8p8` captured and uses `84f2c8c39e3f80634e2fd594e368923eb8b3519efc6e401027c64aab5ac4276b`. Independent run `20261210T020951003Z-16345-7l2si6` matched the authentic source receipt against a full row hash and verified both repaired TextSpan files and all four BIM pins. Its logs identify TextSpan as a changed descriptor input and start the normal descriptor rebuild. The separate registered Rust diagnostic test and the full native WGPU acceptance still await verdicts.

The registered diagnostic file maps to an actual native Cargo `--lib` suite, including a manifest operand, in dry-run `20261210T021012921Z-27358-259s09`. This is routing evidence only. The scoped derive review found no other definite equivalent mismatch.

Actual native Cargo evidence: run `20261210T021321063Z-22807-kzbt7d` parsed a non-fresh-cache `compiler-artifact` event (Cargo `fresh:false`) for `semio_framework_diagnostic` from the sealed repaired cut. Both emitted rlib and rmeta existed on disk. Cargo subsequently reported other prerequisite artifacts. This verifies the compiler crossed the previously failing declaration. The descriptor binary publication, registered focused Rust test, and visible House acceptance are pending.
