# Acceptance Source Custody for f994

Run 20261213T222600603Z-18085-ui38bz records Play build snapshot sha256:f994231e9616172a8596cfd388386750c36472c46fde418e295271cf40b5c8a7. Snapshot reuse keys the exact task together with its extra roots, and verifies the retained task record, receipt, sealed manifest and free lane. An explicit digest pin for a different acceptance task therefore refuses unless that task itself has an existing matching retained record. Reusing the build task record for verify or export is not supported. An automatic pin may instead recapture. Direct script execution in a retained source does not establish issued Original authority or execute target dependencies.

After the actual release succeeds, the authored acceptance commands are:

```text
repo run @semio-tech/semio-tech-play:release-verify --configuration=release --tool=semio --language=en --output=stream
repo run @semio-tech/semio-tech-play:release-export --configuration=release --tool=semio --language=en --output=stream -- /absolute/intended/empty-cdn-folder
```

These targets declare their own source snapshots, may require graph planning, and do not guarantee the same source digest as the build. Verify depends on plugin registry generation, renders the catalog from its own captured source and checks the held published pages. Export verifies and copies the held release cohort to the specified absolute destination; a nonempty destination is refused. Record actual source digests, task and cohort receipts and compare source changes before asserting a same-cut result. The independent CDN checker establishes exported cohort and member properties, not the build source identity. No acceptance or export was executed in this audit.
