# WebP orientation recovery

Restored the missing `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📷️picture-import/🧭️webp-orientation/🟦️.ts` exclusively from authenticated fleet peer `g1-m21`. Its 3,236 authored bytes have SHA-256 `b60daaf38db299e25872019dff8a0309e33706150eb8b2601e6b72837f9306b4`; the source digest was checked before exclusive creation. Peer `g1-m01`, `g1-m15`, and `g1-m20` reported the file missing.

The m21 picture-import caller, existing test and neutral fixture exactly match the live worktree, respectively SHA-256 `7b8eaa1345f71a7b49f289373153e7838a6e63c011225cab6c8232cc4aecfdbc`, `8be6c820e58d5935c6e7d0867fb1d5bd003239fc009b792513c463cee4dee4e4`, and `13b6f7bb614f76cfa134b84f6373b74bd27558ee3c0abaf2030141ed8c210faa`. The restored exports match the caller's `readWebpOrientationV1(file)` and `drawPictureOrientationV1(context, bitmap, width, height, orientation)`.

Direct picture-import module linkage passed in `20261228T173150490Z-38295-ouxzoe`. The existing focused suite passed 16 tests in `20261228T173150517Z-38296-8popnj`, including Sharp-generated orientation metadata, padded chunks and declared RIFF boundary, and browser codec lifecycle. The storage-full diagnostic was intentionally exercised by passing refusal tests. No build was run.
