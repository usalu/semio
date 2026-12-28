# Mounted Rust source audit

Live tree inspection, 2026-12-26. Eight reported references represent seven distinct missing files under `🧰️framework/🔨️modules`.

- `🌱️value/♻️retirement/🔗️arc-custody/📦️original/🧪️tests/🦀️.rs`: missing; `📦️original/🦀️.rs` mounts it under cfg(test). Parent `🧪️tests/original-loan.rs` exists but equivalence is unverified. Recover the intended original-storage tests from their owner before changing the mount.
- `🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📏️glyph-cursor/🦀️.rs` and `📷️fit-cursor/🦀️.rs`: both missing, mounted from the kit module. No same-named Rust files found in the modules tree. Restore the actual cursor implementations or coordinate their completed extraction; empty modules would lose behavior.
- `🖱️ui/🔤️typography/🧩️component/📏️glyph-packing-measure-and-kerning/🧪️tests/🦀️.rs` and `🖼️glyph-rasterization/🧪️tests/🦀️.rs`: missing; their implementation files both exist and mount the absent test modules under cfg(test). Recover the corresponding tests with the typography owner.
- `🗣️dsl/🧬️schema/🫴️receiving/🎟️work/🧪️tests/📥️bank/🦀️.rs`: missing from the receive test mount. A related finite-bank implementation exists in `🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/bank.rs`; API and intended sharing need verification before routing.
- `🗣️dsl/🎟️work/🧪️tests/📥️bank/🦀️.rs`: missing, referenced separately by the archived intrinsic and work test modules. Their adjacent `bank.rs` is a plausible existing funding implementation, but compatibility needs verification.

`repo claim list --json` returned no claims, with 6013 pending stale entries; that result cannot establish ownership. Related ticket names alone do not establish active status. No source was modified and no builds were run. Recheck mounts immediately before any repair because this is a shared live tree.
