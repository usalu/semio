# Mesh preview receipt integration

The g1-m08 receipt and progress implementation were recovered after confirming the live parent SHA-256 `acb7a9b8492807fafa8f9fa33bd1f14cb39690cf1bafc8c4adc6d3fe25b9ea7a`. The peer receipt SHA-256 was `4cf26aac2b6a06d496f2b4fb7324363bd64d1a12680073b9e7a5b7e3b80bd376`, progress SHA-256 `897a1bbcdb295ba6ef40e4ddc54f84566854a70971e4377d46f1372a67db967f`, and transition fixture SHA-256 `f1db23617c87c4344e03a69339865ee2299638180629574c4d0f102140854574`. The previously live receipt matched the g1-m16 version.

The recovered source supplies funded presenter forks, exact identity accessors, handoff decisions, and page-preserving invalidation. The live renderer also requires the `@world-preview/` predicate and a frame marker export; these were added to the receipt. The marker holds the exact identity, page index and final-page flag. The independent small Rust probe is maintained by the coordinator; its result and full renderer integration remain separately verified. No heavy build was initiated by this task.

The coordinator’s isolated Rust probe passed ordered acknowledgment, invalidation and funded fork retirement in run `20261227T082254421Z-77021-t5dmar` with mocked allocation types. Afterwards, the presenter status accessor used by the renderer was added, and the recovered let-chain was rewritten for the crates’ Rust 2021 edition. The coordinator is rerunning the probe for those final changes.

The final isolated probe passed under Rust edition 2021 in run `20261227T082438324Z-82640-mm95qz`, including the presenter status accessor and fork custody. The allocation types remain mocked; full WGPU crate compilation and renderer integration were not verified here.
