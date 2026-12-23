# 🪛️ Replica daemon: overlong finding, launcher consent, and the 15:32 overwrite (2026-12-22)

## 1. `$.findings[0].de: string violates maxLength`
- Producer: the apply gate's delete breaker (`apply-quarantined`). Real German text (1199 characters, limit 1024): "1961 Löschung(en) von g1-m02 wurden unter Quarantäne gestellt statt angewendet: mehr als 1000 Löschung(en) innerhalb von 60 s. Beispiele: <5 long ticket paths>. `repo replica confirm --origin=g1-m02` wendet sie an, `… --discard` verwirft sie."
- Held since 2026-12-22T01:37Z in `.cache/f/quarantine/g1-m02.jsonl`. Deciding it is the operator's call; nothing was confirmed or discarded.
- Failing step: `report::write_health`. It does NOT block publishing or applying (the daemon logged published 14:33, 14:39, 14:41, 14:45 UTC). It freezes `health.json` (stale since 00:14), and `repo replica confirm` reads its findings from that file, so the quarantine could not be decided.
- Fix: texts are bounded where they are built (`render_bounded`/`clipped`, TypeScript twins): samples shrink on character boundaries, count and both languages stay. Vectors in the runtime language fixture and the delete-breaker fixture.

## 2. Launcher consent
- `launcher_consented` compared a file hash with a marker that holds the designated-requirement digest. `identity_digest` in `boot.sh` now computes the same identity (verb `identity-digest`); it prints the marker's `4a07b102…`.
- The installed `boot.sh` differs from the source at the same boot version 57, so it reaches the machine only with a newer boot version or a reinstall. The version was deliberately not raised (the running daemon would install it itself).

## 3. 15:32 overwrite of unpublished edits
- Trigger: after the 9 h gap the daemon ran a receive-only catch-up (rebaseline marker). In that mode every file differing from the fleet head and written before the marker counted as a stale tree: `put` → `replaces_local(stale_tree=true)` → `SetBack` → replaced, copy under `.cache/f/lost/`, no record (same for fleet deletes).
- Evidence: 39 `.lost.json` rows 15:32:24–15:32:58 local; 36 source files; none of their bytes was in any journal before the restore at 15:56; no publication between 14:26:39Z and 14:33:07Z.
- Which of the marker writers fired (register-lag guard, ordered restart, mesh order) is not recorded on disk; the marker is removed when the catch-up ends. An ordered marker is the only kind that sets back an edit on top of the applied row.
- Recurrence: only while `.cache/f/boot/rebaseline.json` exists. Files edited before the marker and not yet published are at risk.
- Today's source before this fix: adds a conflict record and no longer counts a stored blob as published, but still replaced never-published files.
- Fix: `RebaselineEditCase` gained `published`; content no journal recorded that is newer than the fleet head (or has none) is kept and published. Older never-published content is still set back and now recorded in the conflict ledger (deletes and the publish-side restore too). Rust, TypeScript, Python oracle, shared vectors.
- Takes effect only with a native binary built from this source, published to `/Volumes/semio-store/v1/native/darwin-aarch64` and promoted. Running: `fb1d489b…` (21 Dec). Newest published `be2ef157…` is withdrawn.

## Test output
- Delete-breaker TypeScript test: 9 pass, 0 fail.
- Tier vectors, Python oracle: 392 vectors, 0 mismatches.
- `sh -n boot.sh` passes; `boot.sh identity-digest` equals the marker.
- NOT RUN: every Rust test (cargo waited for more than an hour for a lane: "the host volume has no room for an image of its own"; 26 GiB free). The failing-before run of the catch-up test therefore never happened either.
- NOT RUN to completion: the catalog, launcher-first and tier TypeScript tests (`repo test-file` produced no result within an hour under load; stopped). The TypeScript replica rebaseline test (`🔁️replica/🧪️tests/🧭️rebaseline.ts`) was not started.
- Rust sources were neither compiled nor syntax-checked; the changed TypeScript files parse.

## Still to run
```
repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path Cargo.toml -p semio-framework-runtime-language -p semio-framework-replica-delete-breaker -p semio-framework-replica-apply -p semio-framework-replica-tiers -p semio-framework-replica-engine --lib --tests --no-fail-fast -- catch_up rebaseline receive_only cold_join bounded_texts finding overwrites
repo test-file <catalog test> <launcher-first test> <tiers test> <replica rebaseline test>
```
