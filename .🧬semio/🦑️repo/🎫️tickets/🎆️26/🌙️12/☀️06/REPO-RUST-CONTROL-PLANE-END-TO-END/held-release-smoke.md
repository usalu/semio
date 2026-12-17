# 🧷️ Retaining a Held Repo Release for Qualification

`repo cargo --hold --capture=<path> -- build -p semio-framework-repo-cli --bin repo` takes stdin from a pipe. After Cargo exits, repo writes the requested capture and provenance receipt, prints one `semio-cargo-held` JSON record, and keeps the compiler lane and store held until stdin reaches EOF. The capture identifies the receipt and its SHA-256. The receipt identifies the actual executable and its SHA-256. The held target directory provides the containment boundary for selecting the executable.

`held-release-smoke.ts` runs the supported held command. It validates the held-record schema and receipt digest, decodes the receipt with the existing Cargo provenance reader, and retains the exact executable as an independent copy under a unique ticket `🗑️generated/held-*` directory. The existing native executable verifier checks the retained file before the runner invokes its public help entrypoint. The runner releases the Cargo hold through stdin EOF and emits a `semio-repo-release-qualified` JSON record naming the retained binary, digest, lane and capture. The candidate then remains available for follow-up smoke commands even if the build controller retires the lane.

Run from the checkout when the combined release scope is ready.

```text
repo tools exec --light bun -- <ticket>/held-release-smoke.ts
```

The stable installer publishes an authorized frozen release with a matching `release-source.json`, then updates the machine's native entry. A generic held Cargo receipt attests the build and its artifact bytes. An isolated store is available through the Rust installation library's `Store::open(root, platform)` API, which still requires the separate frozen release receipt for release activation. The ticket copy is used directly for qualification without invoking machine publication.

The usage command and synthetic held-record and receipt checks exercised the runner before the combined release. The combined live build held a failed capture after the CLI linked against an earlier registry archive. The runner refused to retain a candidate and released the lease. A warm retry is in progress.

## Retry custody and successful warm link

Warm invocation `20261216T040131993Z-76434-8ol2d2` reached a successful optimized Cargo link after its automatic retry. The hold collector had already encountered a nonzero hold from the intermediate compile-slot refusal. The native attempt emitted that hold before deciding to retry, and `hold()` took and finished the single registered Cargo launch capture. The collector refused the failed observation and correctly produced no qualification receipt. The automatic retry then linked the binary without that capture. The old helper also kept the first failure visible in its terminal log, so the final compiler `Finished` line is necessary to distinguish a linked artifact from compilation failure.

The exact 88,136,480-byte frontend was retained from the matching Cargo target and compiler-unit output before shared quota retired the lane. Both files and the retained copy had SHA-256 `e2b101a62ad8872a84b927510f39a49a86841563ea6dd84479c53c5899c2e92c` (`20261216T043727689Z-33185-a2qie6`). This recovered link supports public runtime probes. The capture still lacks a linked successful attestation and cannot supply signed release evidence.

The native attempt now holds only an inspectable result. Temporary compiler admission or disk recovery leaves the launch available for retry. Each attached Cargo child receives a distinct capture observer, so a pipe reader from an earlier child has no reference to the next attempt's observer. The existing decision failed the new temporary compiler-refusal vector (`20261216T044039574Z-46205-m5yoot`). Exact isolated Rust (`20261216T044251359Z-48636-j72ngg`) and SQLite (`20261216T044130171Z-46958-f88oy8`) matched all six decisions. A full held retry with this revision still needs a qualifying run.

## Applying the authored local job ceiling

The native attach path used its full admitted count even when the caller supplied a smaller positive `CARGO_BUILD_JOBS`. The native jobserver now parses that ceiling with the same safe integer rule as the existing managed scheduler, caps its initial tokens, leaves dynamic growth disabled for a configured ceiling, and removes the consumed setting from the child once it owns a jobserver. Cargo then uses that one pool. This was applied after the current frozen cut.

The exact Rust parser matched all nine existing language-neutral vectors (`20261216T051734277Z-3916-hy509k`). The TypeScript implementation and independent Python oracle passed the same nine cases in the existing test (`20261216T051619590Z-2221-z9rary`). The source attach and live pool change still need a newly linked public Cargo smoke.
