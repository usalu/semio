# Block 3D and 5D IO locks

The new IO read and write routes use the Block hubs mesh module, gated behind its mesh feature. Enabled that feature in all four 3D/5D import/export manifests.

Lock comparison found the hub package absent in the 3D, 5D, fixture-sweep, bridge, and s workspaces; simple dependency-edge insertion cannot resolve that missing package and its transitive graph. Started repo cargo generate-lockfile for Block 3D through the shared Cargo gate; it is waiting for capacity behind existing work. No compiler was started by this operation. A generated lock needs to be validated against each workspace after admission.

The Block 2D preview fixture was also corrected: handle radius is the authored center-to-handle distance, while the rendered glyph is a fixed 8×8. The 3D lock generation remains queued under shared capacity pressure.

Applied exact missing runtime dependency edges where the target packages already existed in the 3D and 5D locks, the fixture-sweep lock, and Block bridge lock; also restored the existing 5D inferences edge. The artifact limits findings fell from 11 to 4 (3D) and 15 to 6 (5D). Remaining findings are missing package graphs, not just edge names. Cancelled unadmitted generate-lockfile to avoid broad version upgrades and submitted full offline Cargo metadata with output under the ticket generated folder; it remains queued.

The full offline metadata request continues to wait for the repository's 512 MiB tool-query grant; the host reported swap pressure and no resolution output. Cargo has not refreshed the missing package graphs. The original generate-lockfile request was cancelled while unadmitted to avoid upgrading unrelated selections.

The full offline metadata request was cancelled while unadmitted after prolonged host swap pressure; its temporary output was removed. It did not resolve or modify the locks.

## Subsequent lock refresh

The repository admission eventually let Cargo resolve the 3D workspace. A metadata query refused to change the lock because the repository passes `--locked` for that operation. `repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path <manifest>` refreshed the 3D, 5D, Block and Block bridge workspaces. The fixture-sweep update needed the index entry for `tinyvec_macros`, and the same operation with the network enabled succeeded. The hub and S workspace updates also succeeded and added the Block hubs package.

`repo limits` over Block completed with zero over-limit findings and four near-limit crate size warnings. The lock refresh and limits check do not compile Block.
