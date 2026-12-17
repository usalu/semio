# Product lane affinity, 17 December

The three physical lane receipts have the same recorded workspace, owner, crate set (`semio-hub`) and release flavour, but they are product lanes, not generic pooled lanes. Their product keys differ:

| Lane | Product key prefix | Recorded snapshot root |
| --- | --- | --- |
| qc2bbd7 | c2bbd7 | c12174b71443 |
| q369692 | 369692 | c12174b71443 |
| q22024d | 22024d | ddb5623e9f50 |

`withRepositoryCompilerStoreProductV1` computes the key from the workspace, manifest, mode, command, producer, arguments, pinned toolchain and, when supplied, the authenticated source-cut digest. The former q369692 owner used the ordinary route; the present c121 paired route supplies an explicit authenticated source cut. That is a real key-input difference even though the recorded Cargo snapshot root is the same. The exact contribution of other inputs has not been independently reconstructed.

`acquireProductLaneV1` derives the lane name from the product key, requires the full key to match `product.json`, and exclusively claims that lane. Consequently the current qc2bbd7 owner cannot naturally acquire q369692's physical target directory. The generic pool's warm-workspace selection does not apply. An exact future paired request can select qc2bbd7 again if all key inputs remain identical and the lane survives; its Cargo fingerprints and actual artifacts still determine which units are fresh. A recreated lane with the same name is not evidence that the earlier physical artifacts survived. No hold, process, or cache state was changed in this audit.
