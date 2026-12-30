# 🔎 Lock impact auditor

`lock-impact.py` is a ticket-only read-only diagnostic for one completed compact lock stage. It checks descriptor path shape, bounded files and entry count, regular files, object/base SHA-256, parses Cargo.lock with Python tomllib and reports package identities, registry additions/removals/checksum changes and dependency-edge counts. Details list at most 20 registry additions and removals per lock; counts remain complete. It does not establish stage provenance, Cargo correctness, source freshness or landing admission. Run only after the actual lock stage exists:

```sh
repo tools exec --light python -- ./<ticket>/lock-impact.py /absolute/path/to/abl/stage.json
```

`repo tools exec --light python -- ./<ticket>/lock-impact.test.py` passed two fixture tests in run `20261229T170109068Z-93124-vnksa6`: language-neutral before/after vectors, valid compact objects, tampered hash and traversal refusal. No real candidate was read and no landing verifier was changed.

## Local package summary

The diagnostic now includes the SHA-256 of the exact stage descriptor bytes and deduplicated local package identities `(name, version)` added or removed across locks, each with a workspace count; it reports complete unique counts and a bounded 20-identity sample. Registry and edge summaries remain. Neutral local vector, receipt hash and two-workspace deduplication tests passed with all four tests in run `20261229T172107143Z-42119-w7qzq7`. No actual stage was examined; this remains diagnostic only.

## Multiple lock slices

The same diagnostic accepts one or more exact `stage.json` paths, up to 32. It reports each descriptor path, id and SHA-256, combined lock/package/edge counts and deduplicated local package samples. It refuses repeated physical descriptor paths, repeated descriptor IDs or bytes, and overlapping lock paths. One argument retains `receiptSha256` and its prior summary. Example after the owner has published all parts: `repo tools exec --light python -- ./<ticket>/lock-impact.py <abl>/stage.json <abl>/parts/1/stage.json`. Supply every actual slice; this tool does not verify group completeness or authorize land. Five fixture tests passed in `20261229T172745776Z-59106-zofrzr`, including two-slice aggregation and duplicate paths/identities. No actual stage or source was examined.
