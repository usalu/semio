# Theme test source repair

The style-translation theme module declared a test file that did not exist in its split owner. The earlier authored theme test and its 12-case neutral fixture remained under the set-cell-format mutation owner. The original test contains both a pure theme materialization law and a mutation/undo law, so mounting it in the translation crate would introduce a reverse dependency on mutations.

The fixture was moved byte-for-byte into the style-translation test owner (SHA-256 976eae63dad9db6f9eb62354e2f1b4524957f28abde0539369b3743190712eb0). A translation-owned pure test now consumes it, covering supported font, fill, border and tint facets, unsupported system colors and metadata, and unchanged input. Only serde_json was added as a development dependency. The old mutation test retains its authored body, with its two fixture include paths adjusted, and is mounted under the existing mutation test module so the original mutation/undo scenario is retained. No production theme behavior changed.

Both include paths resolved and the independent openpyxl/XML oracle passed all cases in run 20261229T202508817Z-76490-6alvbb. Pinned rustfmt parsed the translation law and both mutation test files in run 20261229T202615562Z-78781-s9bne7. These checks do not compile or execute the Rust tests; the original mutation/undo law and the new pure law await the coordinated native suite.

Current SHA-256: translation law 32efbdc5158818f1edb7a12f6cdadbb5904c0cbc00d32081f86be3c3abf1e0cd; translation Cargo manifest 6a129ad855ae1c8355b61b11767983f3469b5cb3417ae30daffe124b227cb846; mutation theme law d5f3584c8aeff88082e3be729604ba3b61758d62cfe63e6d4a685952c087cda9; mutation test mount f115e52db93316db82b6c22f2cab3d7d8194f04d9f149ddcef68e216ba46f304.
