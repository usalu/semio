# Sized original picture owner

`picture_pixels::original` now returns `Arc<Vec<u8>>` backed by the same single copy from the immutable inline source; its weak cache stores `Weak<Vec<u8>>`. The framework `VectorPictureSourceV1::original` port and the drawing adapter use that same owner. The cache keeps only a weak reference; once the last strong Arc is elected with `Arc::into_inner`, the Vec payload can be handed to controlled retirement while the weak allocation header remains small.

The authored native picture test checks same-content Arc identity, recovery of the original Vec by `Arc::into_inner`, exact bytes, and weak-upgrade failure afterward. It has not been run. The existing neutral PNG corpus was checked with an independent Sharp decode and Node SHA-256 after one explicit byte copy: 1 test / 4 assertions, run 20261230T090829933Z-23977-sjlvac. This checks file/pixel preservation, not Rust allocation or retirement.

The coordinated ScenePicture/cursor/raster owner changes and tests belong to the parent worker. No compiler/browser job was started here.
