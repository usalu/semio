# IFC4 Space Authoring

The warm sequence after the tray MEP group begins at #5430 and emits 12 ordered Space groups through #5516. The staged owners use the issued inventory and authored source proofs rather than fabricated product identifiers.

- `bim-editor-space-authoring-prefix-2038-delta`, SHA-256 `4b98fb8fe56e3d5245981d5cfdfda8c1c0c07e853af0fe700006e01d24bb813e`: ordinal 0 without conditions, then conditioned ordinals 1 and 2, yielding the last conditions receipt.
- `bim-editor-ground-finished-space-run-2038-delta`, SHA-256 `800457f32d023aa3dbf34ac39057c44fb62f749f0856f00f2d53838379ed7a15`: ordinals 3 and 4, using retained original split-room quantities and four authored-override absence proofs per Space.
- `bim-editor-upper-finished-space-run-2038-delta`, SHA-256 `96f9cca929d35b0aa8e353cfc16a813d5ebf7985e854ac9e9cfb117c2c1dec0c`: ordinals 5–11, using retained original curved-space quantities and four heated or six cooled override-absence proofs per Space.

All three stage manifests passed native overlay verification against canonical 2038, SHA-256 `80cb3116d6373a685ac2b622b93967443f65cc12221cecd15aaa9d90a25d0d70`, run `20261213T204545840Z-84376-b438f3`. The verifier parsed Rust and checked overlay consistency; it did not typecheck or exercise one-item turns. Module declarations, host ownership and an integrated funded House fixture are still required. No Cargo or live source writes were performed.
