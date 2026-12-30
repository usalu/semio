# Fleet editor diagnostic

The fleet host census was readable again in the 20:05 UTC sample. A read from g1-m01 returned both local stage manifests as absent in `20261229T200610115Z-76521-ganeqf`. Repo's declared `cargo carried` operation can send an exact source tree independently of that replica. Its native test action uses the provided workspace with `--locked`.

The held md4 overlay matched all 15 staged files and framework lock `951e892c9e260172d5a6d5439905c8ed598652a7aea70f29369857bfc61c4501` in `20261229T200720569Z-79331-uyhn7q`. Sending the entire overlay failed because it contained a generated `.nx` link. The narrower framework source had 66,259 regular files and no links under the carriage exclusions. In a separate scan, all 614 framework Cargo manifests were parsed and their declared dependency paths stayed inside the framework tree.

The framework upload completed in `20261229T200936342Z-84879-l1xms7`. The fleet stored 131 compressed packs at about 263 MB under source digest `200c5e042926647fb6780112dd1f48e2e70a5f9de2d5d3c00809728fff8cf9a6`. The digest can be retried without resending the stage when a worker can take it.

```sh
repo fleet run --on=any --seconds=1800 cargo carried . --source=200c5e042926647fb6780112dd1f48e2e70a5f9de2d5d3c00809728fff8cf9a6 --action=test --configuration=prototype --parallelism=1 --packages=semio-framework-editor --lib --filter=component::tests::pick_targets_reports_line_and_token
```

g1-m01 and g1-m12 lacked scheduler registration. The uploaded action reached the scheduler, which respected the explicit holds on g1-m14, g1-m03 and g1-m02. The scheduler measured no usable headroom on g1-m17 and g1-m21. Automatic placement gave a terminal refusal when the replica divergence report did not arrive within its observation deadline. No remote test began, and the original local md4 owner was kept active.

The retired and undeclared cache collection preview `20261229T200538543Z-75019-6ti5sm` returned no removal plan. The Cargo-store preview `20261229T200458234Z-73302-6bfv49` found no removable idle compiler lane. No cache content, other team's checkout, or scheduler hold was changed.
