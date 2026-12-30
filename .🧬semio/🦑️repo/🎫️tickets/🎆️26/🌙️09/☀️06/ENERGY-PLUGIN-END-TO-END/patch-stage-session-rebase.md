# Patch-stage session create: detached landing review

The detached candidate is `patch-stage-session-rebase.patch`, generated and exercised by `patch-stage-session-rebase.ts`. Its SHA-256 is `9c16b7f916354256b77bc1ce6f576eed02bd14c3c9d2518286f9b18bc1f353d0`. It changes no live framework owner. The candidate adds explicit absent-preimage create records with a separately hashed blob, retains existing patch semantics, rejects parent/child create overlap, and creates the overlay leaf exclusively. It does not include the separate Unicode patch-path proposal.

The exact Energy session target is `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧪️tests/🎛️variation-queue/🦀️.rs`; its proposed blob SHA-256 is `e4318907bb308ad62c0c7e7a15af05d3a4b9665eba3a61db79164d551ac8dabb`. The current target is absent. The real descriptor has three existing patched owners and five pinned inputs. The actual patched reader loaded in memory admitted all four entries against their live preimages and pinned hashes, including the exact absent target and blob.

## Exact owner preimages and postimages

All paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/`. Hashes are SHA-256.

| Owner | Current preimage | Candidate postimage |
| --- | --- | --- |
| `🩹️patch/🧬️schema/🔣️.json` | `1e66fc20311055f01b8129072d67b6b02785762e624b492491ead44a2f6f8fef` | `886a0b5ec9982368d2be1eff5af74bb6d0ddb7ec414d256266f79909a9985f6c` |
| `🩹️patch/🟦️.ts` | `55e78457e01df84ce9a420e683114c3b827bccf5d654844f3f52c74e6ee5f304` | `43ae01f5a12bc8d6a31148cff414c9eebcb122a5db3adb05a2c5143384008700` |
| `🟦️.ts` | `abaea40e6dea329744386f71a45025e789b8b1d714b147e1fa14d1de211ea85b` | `d69eca00f2f64a13975d569f5f7a4bc462134b6e8a18fb239e4fb04e0a171a77` |
| `🩹️patch/🧪️tests/🟦️.test.ts` | `ed50bbc3eaf38d90d145d560454e649f5f7fa4794269d5a17c7d36f1fc5dbbc6` | `a5f47f59881f73d11988b6d56fe7f50c1ea8d91569a66189e24e8207d170ed54` |

A read-only claim query reported all four available at observation time. That is not a claim and is not a guarantee of continued availability. Recheck all hashes and acquire the scoped shared-tree claims immediately before any proposed live batch.

## Evidence and route

Managed light run `20261230T082822830Z-30605-9x7mhi` exercised the patched actual reader and actual real-folder materializer in memory with the exact session target, separately held tiny synthetic existing images, and the unchanged production policy. It checked output bytes and unchanged source, and refused an occupied live target, a preexisting overlay parent symlink, an inserted leaf after the guard (exclusive create preserved that leaf), and both orders of parent/child create overlap. The scratch real target measured exactly 256 absolute UTF-16 units. The harness owned its scratch directories exclusively and removed them after identity checks; it did not copy tracked sources into the ticket.

The older managed run `20261230T081946084Z-97146-ot0sln` exercised the full actual `withPatchOverlayV1` on a tiny synthetic tree, but used a synthetic 512-character test policy. It is not evidence that the full standard allocator accepts the exact session overlay. The short BEM ticket generated directory still has an absolute base of about 103 UTF-16 units, whereas `stageOverlayPathV1` rejects any overlay path over the protocol maximum of 64. Consequently the optional full exact BEM overlay exercise was not performed, and no policy override was used for the exact target test.

The source route is present: the native stage-lock handler tries its existing `stage.json` and declines a patch-only stage; the CLI then has a script-runtime fallback. The TypeScript build door imports the stage command, its Cargo command selects `withPatchOverlayV1` for `patch-stage.json`, and the overlay calls `readPatchStageV1`, which imports the patch schema. This is source-level routing evidence, not proof that a particular sealed or bootstrapped installed executable has loaded the candidate. A `stage.json` alongside `patch-stage.json` is refused. This candidate implements staging only: existing lock projection and guarded tracked landing do not yet accept these create records. A create-only descriptor is also outside the existing schema, which requires at least one patched file.

## Focused test owners

After a coherent safe mount or supported isolated staged environment, use the Repo `test-file` route for these exact paths, with the common prefix `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/`:

- `🩹️patch/🧪️tests/🟦️.test.ts` — reader and candidate create contract.
- `🧪️tests/🟦️.ts` — overlay behavior.
- `🧪️tests/📌️interrupted-run/🟦️.ts` — interrupted overlay behavior.
- `🔁️change-sync/🧪️tests/🟦️.ts` — synchronization owner.
- `🦀️cargo/🧪️tests/🟦️.ts` and `🦀️cargo/🧪️tests/retention.test.ts` — Cargo integration and retention; these include real Cargo ingress and must be scheduled under the existing capacity coordination.

A dry-run of the first three and Cargo main selector, `20261230T082854561Z-43664-2bmqb0`, resolved them to the host `build-test-file` Bun runner. The proposed test source, full Bun suites, TypeScript checking, native execution and Cargo were not run. The relevant existing SDK patch tests should also be selected at integration review; this patch does not change the SDK guard.

## Remaining boundaries

The path guard and exclusive leaf creation refuse the tested insertions, but pathname-based recursive directory creation cannot prevent an adversary from replacing an ancestor with a symlink after the guard. Correctness currently depends on exclusive custody of stage, source and overlay trees during the operation; no adversarial post-check parent swap proof is claimed. The real-folder identity and cleanup similarly require custody against concurrent replacement.

The reader captures descriptor and patch content but its verification does not independently re-read their bytes after parsing. A complete publication/landing contract must address descriptor, patch, blob, source and pinned-input custody through the final gate without introducing unbounded repeated synchronous scans. Case-insensitive and Unicode-normalizing filesystems, hardlink and directory replacement races, crash/cancel cleanup, cross-platform exclusive-create behavior, full limits and actual guarded landing remain to be verified. Existing SDK UTF-8 path limits remain unchanged and the separate Unicode issue remains unresolved.
