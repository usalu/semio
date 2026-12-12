# Shipped House IFC4 and BCF Regression

The existing IFC-owner assertion uses the smaller IFC export fixture. That fixture contains neither `sr-main` nor `w-b-south`, the components selected and isolated by the shipped House's headroom issue. A separate managed check verified that the shipped JSON contains those exact authored IDs and matches the neutral House BCF fixture. For the preserved real c925 IFC4, IfcOpenShell and SQLite confirmed one parent `IfcStair` named Main Stair and one `IfcWall` named Basement South, with distinct actual GlobalIds, in `20261211T010336740Z-7915-1l6p3j`. The current oracle has already rejected the historical paired BCF because it cites different IDs.

The new staged regression uses that shipped House JSON. It generates an IFC4 artifact through the real exporter and decodes the emitted bytes. It independently locates the parent stair and wall by IFC entity type and name, checks that their emitted IDs match the artifact registry, and requires the BCF selection and isolation serialized from that same artifact to equal the decoded IFC IDs. The existing miniature both-schema and omitted-wall assertion stays in the same test module.

`ifc-house-pair-stage.ts` produced `🗑️generated/pj` from the exact `pi` patch in `20261211T010441779Z-8753-9jvvml`. The patch SHA-256 is `840c39630abb9ab38856b03c3670c7148fbbaa937e96ec3a703ab9635cb8385a`. The shipped House asset SHA-256 at stage creation is `739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b`. The new stage changes one testkit postimage out of 24 existing files and retains the exact other 23, including manifests and lockfile. A separate Tree-sitter check parsed all 22 Rust postimages and located exactly both tests under the intended module in `20261211T010510019Z-9084-5hh1ky`. Read-only patch application check passed `20261211T010510006Z-9085-6tiwpb`. There was no Rust compile or native test execution.

Once the machine has ordinary admission and the action's disk budget fits, the two assertions can share one IFC-owner build and run sequentially. The `identity_parity_tests::` test filter must yield exactly two named tests and two passed in the nested Cargo result.

```sh
repo stage cargo <pj> --store=shared --configuration=prototype -- test \
  --offline --locked --manifest-path ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml \
  -p semio-s-artifact-bim-model-ifc --lib --features testkit -j 1 \
  identity_parity_tests:: -- --test-threads=1
```

This stage does not complete the owned cold mounted BCF path or replace the actual browser paired export. The old compiler lane is gone and the current installed sealed entry still predates the tested remote-only snapshot guard. The local daemon advanced to a live `run` heartbeat from store fallback `5f69e623…` `20261211T010534855Z-9492-7wjgy0`; an exact bridge-upgrade acceptance and worker eligibility remain separate. The Mac still had memory pressure warning and minus 1,343 MiB ordinary spare at 01:05 UTC. The six browser format exports, shipped House/Office/edited Demo, fresh paired production bytes, registered Stdio tests, and native House interaction remain open.

A read-only fleet status showed two ready workers with only about 4.9 and 5.8 GB last reported host disk free. g1-m14 had about 73.8 GB free and was reporting a readiness backoff. The bounded doctor request `20261211T010602744Z-9880-ba48gr` exited 2 with “scheduler status is unavailable for g1-m14.” It did not reach a worker. The request automatically promoted a repository runtime seal, which is not an exporter build or a remote Stdio result.

The pinned successor `🗑️generated/pk` retains the exact `pj` patch bytes and all 24 write postimages. It adds one read-only input for the shipped House JSON and includes the expected SHA-256 in the stage descriptor. The descriptor SHA-256 is `5621f4726c1ff6ed3de422620cd5d265b24e211ddcace006db10506ab51e9021` from `20261211T011238431Z-15934-guqsb9`. The current direct-source stage reader loaded that exact descriptor in `20261211T011302538Z-16241-mn60vv`, validated all hashes and confirmed the input is absent from both write entries and changed-byte storage. Use `pk` in the command above when the pinned-input stage route is active. The actual built overlay and Rust receipts still need verification.
