# Hub release lock for Energy editor owners

The model lock already held local version 0.1.0 rows for the air-design and direct-reduce packages, with both edges on the Energy editor. Their live manifest identities and all 26 mandatory dependency identities match unique local packages in the Hub lock. The Hub lock lacked the two package rows and the editor’s two direct edges.

The scoped reconciliation used the model’s locked identities and each referenced manifest’s production dependency list. The packages are outside the Hub workspace membership, so their test-only dependencies remain owned by the model workspace. The parsed before-and-after check confirmed exactly two package rows and two parent edges were added in `20270101T122621764Z-43822-27bwll`. The current Hub lock SHA-256 at publication was `4a3b497db5460c9091d5e23fc9b81f6dc7afe710b714fe565de7fc9679e5a125`.

The independent TOML check initially rejected the missing air-design edge and now passes both editor-owner and release dependency-separation laws. The file-transfer ownership law still passes on both locks. Native locked resolution is pending the build grant. A subsequent release-cut scan detected channel and portable-transfer source drift outside this lock change. [Runtime dependency inventory](hub-release-mandatory-lock-edges-20270101.md) · [File-transfer lock](file-transfer-lock-custody-20270101.md)
