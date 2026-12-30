# World interaction source closure

The native-only world interaction crate exceeded its 262,144-byte closure bound by 307 bytes. Moved the existing pointer-ray and ground-point conversions from `🌍️world/🧵️interaction/🧲️handle-drag/🦀️.rs` to the already-required `🌍️world/🧲️cursors/🦀️.rs`, alongside its existing viewport and ground-picking helpers. The caller still uses the render viewport without clipping an armed drag and uses the same ground fallback. No quota was changed.

The interaction file changed from 10,026 to 9,287 bytes, a reduction of 739 bytes. Applied to the coordinator reported closure of 262,451 this projects 261,712, leaving 432 bytes. This arithmetic is not the real closure scanner receipt and concurrent changes can change the total. The crate is excluded from wasm32 p2 but matters for native closure.

The ticket `🐍️verify-world-handle-pointer.py` compiles the relocated source functions and checks viewport offset, an out-of-bounds armed pointer, ground conversion and absent-ground fallback, using deterministic camera/projection stubs; run `20261229T175706761Z-21516-klzvct` passed. This does not compile both full native crates or prove the original scanner result; those remain required.

The real native closure scanner subsequently confirmed 261,712 bytes across 8 files and 3,574 lines (`20261229T175733890Z-41117-9o0cny`). The pinned build lane had no world-cursors or world-interaction fingerprint; no additional Cargo job was launched. Actual sources were checked for the pre-existing direct dependency, both public exports, matching adapter imports and all four call sites (`20261229T180704023Z-36802-r9pcvf`). The full native type check remains unverified.
