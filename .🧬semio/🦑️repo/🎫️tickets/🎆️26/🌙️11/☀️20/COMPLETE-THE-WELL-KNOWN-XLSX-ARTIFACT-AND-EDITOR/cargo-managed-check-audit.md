# Managed Cargo Check Audit

The repo-owned low-work route for the current XLSX Base library is:

```text
repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --locked --offline --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml' -p semio-s-artifact-stdio-xlsx-base --lib
```

This checks the live package library and its selected dependency closure using the shared Cargo store and one requested job. It uses the managed Cargo ingress and preserves its capacity grant, disk gate and per-unit compiler admission; a shared store permits existing compatible artifacts to be reused, but no cache-hit rate is guaranteed. It does not execute tests, check every feature or platform configuration, validate other unselected workspace packages, or typecheck the separate ticket-only candidate overlays. A full workspace/all-target check is broader and can cost materially more; it is not a light query.

The repo classifies Cargo `check` as compiler work. The authored light subcommands are metadata, tree, locate-project, lockfile operations, fmt, pkgid, verify-project, read-manifest, search, version and help; they cannot typecheck production code. `repo tools exec --light` documents that flag for short queries, not a way to make a Cargo check safe to run outside admission. A prior actual `repo tools exec --light rustup -- run stable rustc` test was still gated and queued behind active work (run 20261212T222103252Z-50060-usrtra, cancelled). Using direct rustc, a preexisting binary, an isolated store, a cold lane, or reduced custom memory reservation is not a substitute for checking the intended live production closure under the normal ingress.

The current base manifest declares this workspace at the XLSX root. The prior check for the smaller inferences package reached the 300-second MCP boundary without a compiler verdict; the existing 1,348 MB worksheet check remains queued. At sample 1797115307112, current headroom was 705 MB and the disk gate reported hard pressure. These are transient status observations. No additional compiler was started during this audit and no estimate was overridden.

The sealed command implementation does not freeze live product sources. A shared-lane check cannot prove the separately composed ticket overlay without a supported pinned-source ingress; the source snapshot audit records that limitation. Inspect the completed check's exact input receipt and any retries before treating it as evidence for a particular shared-tree state.
