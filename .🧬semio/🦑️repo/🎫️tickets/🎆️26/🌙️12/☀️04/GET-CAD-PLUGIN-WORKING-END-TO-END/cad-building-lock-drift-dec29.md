# CAD archive and store-sync lock drift on December 29

The early 11:10 UTC audit covered the live source then. The Store Sync manifest changed at 11:42:51 UTC and the Channel Archive manifest changed at 12:01:32 UTC. The Building request started at 11:07 UTC, waited for memory, then ended at 12:25:55 UTC with Cargo exit 101 because the standalone lock needed an update. That last result came from Cargo dependency resolution before compilation. [Building log](/Users/ueli/Documents/semio/.cache/f/runs/20261229T110754410Z-12979-7os6ja/output.log)

The latest live manifests declare two new unconditional path dependencies. All five CAD-related locks already had the provider package.

- `semio-os-channel-archive → semio-framework-replication-mutation` was missing from Hub and all four standalone CAD extension locks.
- `semio-os-store-sync → semio-framework-replication-mutation` was missing from Hub. The standalone extension closures do not include Store Sync.

The repair inserted those six edges and preserved every other byte across the five locks. A second closure audit found zero discrepancies across 394 Hub members and 4,482 reachable manifests, plus 637 Building manifests and 529 each for Energy, Structure and Shape. The independent SQLite and byte-reversal check confirmed every package identity, version, source and checksum. Run receipts `20261229T123132527Z-91335-vuibr7` before repair, `20261229T123242865Z-95639-yu8aam` for SQLite and `20261229T123301386Z-96583-77jxpl` after repair.

| Lock | Package count | Repaired SHA-256 |
| --- | ---: | --- |
| Hub | 5,254 | `4fa86f1126b1e28d6e2a6d12ae5cfa3da652f12f45ba8f0b5c23e924d6c20018` |
| Building | 700 | `bba8c569f72eb7da7175a3c568f37e4aad87b06aa36e7c01e4dba92047d4b1d1` |
| Energy | 592 | `83fa776dfb8303f8fce4ea3246642454ea006467e6b4ba12a7b6384897b68cf8` |
| Structure | 592 | `4042f9619df345871d63b33c72fa8c27a25211597e9d4332adf45928ef2786b6` |
| Shape | 592 | `0773be63ff185cd5999dc469aac8c1012928093144c0d4f33f9f60a5b0126a5f` |

An independent Node semver check matched all 259 existing Building dependency requirements against their locked versions. The path feature check also found the same Archive edge for Building and Energy before repair, then returned zero missing edges across all four extension feature closures after repair in `20261229T123411998Z-200-wrq8sf`. The selected Cargo rejected the subcommand form of `metadata --lockfile-path` and required its authenticated compiler ingress for a real metadata query. The read-only alternate lock probe never wrote a live lock. [Path-edge audit](cad-lock-edges-dec29.py) · [Version input projection](cad-lock-versions-dec29.py) · [Feature closure](cad-lock-features-dec29.py) · [Byte and SQLite verifier](cad-lock-verify-dec29.py)

The official scoped stage resolver created an overlay from a scratch Building workspace manifest and found exactly one affected workspace. It passed with “already current” after its tool-query capacity became available at about 12:56 UTC. That result applies to the 12:29 overlay, which predates the following Store Backbone change. [Stage resolver](/Users/ueli/Documents/semio/.cache/f/runs/20261229T122907239Z-83738-prxjb3/output.log)

## 13:19 UTC follow-up

The shared Hub lock changed from `4fa86f1126b1e28d6e2a6d12ae5cfa3da652f12f45ba8f0b5c23e924d6c20018` to `4a7cff429459640e543990cc65e7db6fc87ffed84477e2a5c0a2c832b420ff22`. Reconstruction from the retained bytes verified the only change was adding `semio-os-store-backbone → semio-framework-job-payload`. Store Backbone declares the dependency unconditionally at Cargo.toml line 29, modified 12:42:13 UTC. The designated path resolves and the provider package was already in all five locks. [Reconstructed Hub diff](/Users/ueli/Documents/semio/.cache/f/runs/20261229T131900136Z-61816-j92nlf/output.log) · [Manifest and preimages](/Users/ueli/Documents/semio/.cache/f/runs/20261229T131921479Z-73171-ij42i5/output.log)

The shared Hub lock was kept. The same edge was inserted in the four standalone extension locks. SQLite and exact byte reversal verified that the insertion preserved all other bytes. The follow-up path-closure audit found no discrepancies in any of the five workspaces. [SQLite and byte reversal](/Users/ueli/Documents/semio/.cache/f/runs/20261229T131950345Z-89487-nr8c8d/output.log) · [Follow-up closure](/Users/ueli/Documents/semio/.cache/f/runs/20261229T131950344Z-89488-p9i7vq/output.log)

| Lock | Current SHA-256 |
| --- | --- |
| Building | `46fb508775f4e8ae269432bcab7a51db7b2bbc37d347e548d2c8a8ee6b97898f` |
| Energy | `f1ed5fdeccade8922d630ee1e4dd58d4b9aa4c58d216f3b88ae372432d4dc26f` |
| Structure | `0e127ce2636874fc495540f57f1b20dcff87a5b99eacb148aa48960546a95c40` |
| Shape | `443dbfb8754646de3c0d865d920a95478a52751ca61e59fafcddd4955b9b86de` |
