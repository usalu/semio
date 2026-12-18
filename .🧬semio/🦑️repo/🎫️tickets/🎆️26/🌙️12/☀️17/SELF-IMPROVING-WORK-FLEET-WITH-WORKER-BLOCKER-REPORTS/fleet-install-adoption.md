# Fleet install adoption

## Findings

- Server (g1-server) installs generation 516bbe88 now; receipts e94f0f4e and 516bbe88 match the checkout's contract digests, 691b1e63 does not (host-capacity ledger contract moved after it was published). A dry run of the selection on g1-server (real store, real registry) answers `current`, so selection, signatures and payload records are sound. Tests of `adoptGreenRepoReleaseV1` pass (15/15) when the scratch directory has no symlinked ancestor (`/var/folders` on macOS fails with "Physical artifact capture parent required": set `SEMIO_RELEASE_PROOF_DIRECTORY`, a test-environment issue only).
- Workers do not fail in the selection; they fail before it. `repo run repo-mcp:install` is a `promotion.current` command: it must first promote an implementation from the *current live tree*. On a worker the live tree is a replica that lags (`replica-catching-up`: m03, m13, m14, m15) or holds a peer's half edit (ENOENT of an imported file, "No stamp native.publication is declared"). Promotion is then blocked and the command ends with exit 75, although adopting a published binary reads no source of the live tree. The install flight retried 5 times and recorded "repo install failed (exit status: 75)" (m14, m16-24).
- Where it does reach the install, adoption was refused for `incompatible` (published contracts differ from the checkout, correct by design) or crashed once (`request.kind` of undefined in `greenPayloadPresentV1`, a transient state of a worker tree; the current code cannot produce it).
- Second cause on most workers right now: `package.json` (staged, 06:15) declares `axe-core 4.14.1` and `stylelint 18.2.0` that `bun.lock` lacks, so the dependency store refuses before any install (m07, m11, m12, m15, m16, m18). Regenerating the lock (`repo dependencies lock --scope .`) was started; see status below.
- Remaining, not fixed: capacity waits of 5120 MB for the install's promotion on 8 GB hosts (g1-m14-1), `@iarna/toml` dangling node_modules (m10, m20), Ambiguous Native storage backing (m17), pacman (m04).

## Fix

- Sealed policy `promotion.adoption` (schema + policy + `sealedAdoptionEnvironmentV1`): when a `current` command finds no promotable live tree and was started with `SEMIO_REPO_INSTALL_SOURCE=green|heal`, the trampoline runs the newest sound snapshot with the source set to `adopt` instead of exit 75 (bilingual notice `currentAdopting`). Without a sound snapshot or with another source (`live`, `adopt`, unset) the refusal stays.
- Green policy `sourceAdopt` and text `adoptRefused`; `requireGreenAdoptionV1` makes an `adopt` install take a generation or fail with the reason, never compile from a tree that could not be loaded. `buildFrozenRepoReleaseV1` uses it.
- Tests: trampoline process test (refusal, adoption for green and heal, refusal for live/adopt/unset/no snapshot), store test pairing the sealed policy with the green policy values, green test for `requireGreenAdoptionV1`.

## Mesh `adopt`

`repo fleet mesh call <origin> adopt <digest>` adopts a sealed replica code snapshot (`<store>/v1/bootstrap/code/<digest>`, boot program and replica restart), not a repo binary; no gate verb installs a repo generation. Not run on a worker (it restarts the replica). `mesh reach` and `call g1-m14 status` work.

## Status after the work

The change reaches workers through the replica and their next sealed promotion; at report time workers still showed their old failures (`repo fleet why-not-ready`: m01 m02 m06 expired records, m03 m13 m14 m15 replica-catching-up, m08 memory-low, m07 m11 m12 m16 m18 stale lock, m10 m20 @iarna/toml, m17 storage backing, m05 m19 retired, m09 no record). No worker runs the fresh binary yet; none was verified.
