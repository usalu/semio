# Pinned component lock settlement

Compared live Cargo.lock and 🌎️hub/Cargo.lock with pinned source cut 49057d1cb8cd. Prior to settlement, package-block comparison showed exactly one root difference (semio-framework-capacity-estimates missing semio-framework-process-identity) and two Hub differences (semio-s-artifact-layout-layout-engine-export-primitives missing semio-s-artifact-layout-layout-metadata-index and the absent metadata-index package block). Lock headers and every other package block matched.

The three owner manifests, the process-identity dependency manifest, and root, Hub and Layout workspace manifests were byte-identical to their pinned versions; all were re-read immediately before the edits. Only the three corresponding live package blocks were settled. Both resulting lockfiles matched the pinned files byte-for-byte at write time. No sealed snapshot was changed and no build was started.

## 10:26 UTC source cut ad243156e863

The managed component driver resolved both locks offline on its sealed source cut. Comparison against live lockfiles found eleven new Repo CLI package records and only the corresponding dependency edges in the existing CLI block, including its already declared checkout-snapshot lease edge. The Hub lock changed only the existing Hub routes package's admin-routes dependency edge (`20261220T102631127Z-39368-ly8tyu`). I verified the workspace and every affected package manifest byte-for-byte against the cut, confirmed exact locked file identities, and settled the two live lockfiles to the managed Cargo output (`20261220T102655592Z-39832-93n7uf`). No external package version or checksum changed.

## 10:46 UTC live owner preparation

The next descriptor run reached the repository owner’s locked Hub dependency preparation before it could create its internal source cut. Its planning view predated the two just-restored replication dependencies. The managed nightly Cargo produced a zero-version-change preview for Hub, root and Composition (`20261220T104604017Z-58868-yolyn1`). The subsequent offline workspace resolution verified two production dependency edges in each lock, native decoding loan in retained replication and paged text in its diagnostic owner. The Composition lock also picked up the already declared framework async dependency of the Procedural 2D viewer (`20261220T104637789Z-59195-jvarji`). No external package version or checksum changed.
