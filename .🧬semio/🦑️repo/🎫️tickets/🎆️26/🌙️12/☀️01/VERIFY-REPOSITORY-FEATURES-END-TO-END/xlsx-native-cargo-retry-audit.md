# XLSX Native Cargo Retry Audit

At inspection, `🗑️generated/xlsx-escaped-native-package.log` was still active and showed `cargo-growth` requests waiting for free memory and a `rustversion` unit held by active swap. No terminal capacity failure was identified in that log at the time. This is a wait observation, not a result; do not queue a duplicate while it remains active.

If the run terminates without executing the intended targets, the supported conservative retry is:

```text
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-stdio-xlsx-base --test mutation_laws --test canonical_save_laws
```

The base package Cargo manifest declares these exact two integration targets. No trailing name filter is present: the earlier `xlsx-text-native-current.log` ran a library test binary with two filtered tests and reported zero executed. `repo cargo --help` documents shared storage and the core limit; its unit cache and fleet cache may reuse matching completed units, though no particular lane or cache hit is guaranteed. Single parallelism is a conservative concurrency request, not a fixed memory reservation or an assurance of admission. The Cargo ingress and host warden remain active. `repo capacity run --memory` is an explicit reservation for ad-hoc commands; Cargo already receives managed admission and an outer fixed grant is not established as necessary or sufficient for this run. Inspect the eventual error and source-snapshot identity before claiming or retrying any result.
