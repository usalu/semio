# Fleet project evidence

The project catalog reads workspace project descriptors, with Cargo packages and JavaScript packages as fallbacks. A manifest records local presence at the time the catalog was scanned. Recent replica journal events supply worker-attributed editing evidence for the most specific declared source directory. Presence inferred from a recent publication is confined to that report's time window. Active dashboard development processes supply running evidence when the worker and declared project target match exactly.

Each fleet host scans its own checkout on the inventory cadence and publishes a bounded store-only project presence record. The report contains only manifest identifiers, checkout-relative roots, the origin, and the observation time. The console joins an unexpired report from the same origin to exact project identifier and root pairs. A missing match leaves the corresponding state unknown.

Owner-pool presence files report cached inference work and carry no attribution to a worker checkout. They provide no project presence evidence.

The sidecar bundle and two synthetic presence tests passed in Bun. Node passed the same tests. A read-only local run observed 1,023 manifests in 2.606 seconds and published no file. An independent Python JSON and TOML reader produced the expected synthetic edit evidence and Cargo names. No fleet process was deployed or restarted for these checks.
