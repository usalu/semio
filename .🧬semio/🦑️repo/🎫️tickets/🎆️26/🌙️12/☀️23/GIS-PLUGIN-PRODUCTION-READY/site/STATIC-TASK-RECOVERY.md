# Static task owner recovery

On 2026-12-28 the owner was absent locally and in the held build snapshot. The fleet mesh returned independent byte-identical copies from g1-m03 and g1-m21. Other peers returned older variants or missing. The owner exports the symbols used by current receipt and backend callers. Each absent file was created exclusively, without replacing existing files; decoded bytes and SHA-256 were checked against both peer responses.

| Restored path suffix | Bytes | SHA-256 |
| --- | ---: | --- |
| `🏗️build/📥️caller/🎯️static-task/🟦️.ts` | 19568 | `77e7cc014d871b3992cfe5700f53ba0fa183d3f195dafec77eec029977198901` |
| `🌐️vite/📥️artifacts/🎫️generation/🟦️.ts` | 6065 | `6064fbd41539cb5abe47c5456b4dc5695601a84afe8d4201c7c02e64a8f6986b` |
| `🏗️build/📸️snapshot/🪪️producer-grant/🟦️.ts` | 9489 | `17d159759ea2d97f9b97f1f5cf2af5bc04b1ace9e2f6bbe39d3d406ea3378c8e` |
| `🏁️scheduler/🎫️generation/📬️receipts/🟦️.ts` | 8475 | `f42acaef2170ff8d38ba6e0f7e8664b4b204748c6621c08fdd44e5d210e833ed` |
| `📥️caller/🎯️static-task/🧬️schema/🔣️.json` | 1925 | `f78c9cb5a874ecdef8aa58d16379d4d3b5abdfee534508570ae80ea944185e4e` |
| `📥️artifacts/🎫️generation/🧬️schema/🔣️.json` | 361 | `8833da3964845047a284c14031bcaebd0c178340e0c6e4d77b33bbf6c87ad071` |
| `📸️snapshot/🪪️producer-grant/🧬️schema/🔣️.json` | 2393 | `5b42cc11aaa78c8a27fd53f5256d044c881dee88778fe271f15236e1360a7e71` |
| `🎫️generation/📬️receipts/🧬️schema/🔣️.json` | 848 | `e71d6dbf3a199cb6a70ae53a4faeac1b7322c1116ffba3fa8dc31f0c89945466` |

The owner has 26 distinct direct relative imports; all resolve with exact path spelling (including case), and all eight restored files still match their peer digest. Three restored TypeScript dependencies also have their own direct schemas and other relative imports present.

The initial lightweight Bun import failed because the pre-existing `📸️snapshot/🪪️site-grant/🟦️.ts` does not export `withSnapshotProducerSourceV1`, required by the recovered static-task owner. The following focused repair addressed that mismatch; fleet promotion remains unverified.

The initially queued fleet command was cancelled; bounded read calls used the signed mesh CLI. The blocker report failed with `g1-server staged append size` in the blocker event log.

## Producer source custody

Independent g1-m03 and g1-m21 site-grant copies matched at 16,482 bytes and SHA-256 `98842b4756301c3d4f0b00a5861913e3881705511b83c2c63b9c124124b1e4fc`. Their focused producer-source implementation was added to the existing live module, extracting its existing source-borrowing function while preserving the live selection check. The producer scope rechecks the issued marker, lease, physical source, graph proof, invocation and descendant control. The new live module hash is `031b9036a951a22b347adef97f4e2b265ce65e22fe1f265e97603b49e4d7f485`.

The static-task owner now imports successfully. The focused site-grant fixture passed two tests with five assertions, including forged producer tokens and exact site selection. It does not exercise a fully issued positive producer grant. No heavy build was run.

## Positive custody fixture and graph projection

The existing `🎯️static-task/🧪️tests/held.test.ts` creates a synthetic private repository, captures and leases a snapshot, issues a site grant, projects a retained graph and runs a producer child without a compiler. Initially run `20261228T122031452Z-28486-ab63ge` failed before producer issuance: the graph projection schema requires `generation` and `leaseDirectory`, while the local projection code omitted them.

The existing g1-m21 graph projection implementation, SHA-256 `309441bf6046c8caf317805eb2c250b20388b7f6ecd33ce6aabb60087560b96f`, obtains the authentic queued generation through `readHeldQueuedResourceLeaseGenerationV1`, binds the lease directory, rechecks queue and claim identities, and verifies the marker. It was applied after checking the exact local variant and its differences; the schema was not relaxed.

Rerun `20261228T122223815Z-34400-p8376h` passed the graph projection and the real producer child: it checked one binding and seven outputs, successful child execution, and seven settled artifacts. The next site child failed independently with `Exact issued static site receipt required` (exit 1). The full fixture therefore remains failing; the separate post-return producer-token revocation was not directly asserted. No site caller files were modified.

## Static site handoff

The site-child refusal was caused by absent `graphReadProof` and `staticPrerequisites`: the live site-task handoff accepted neither fixture outcome argument and issued neither proof nor receipt. The existing peer site-task implementation issued the graph projection and settled static outcomes through the existing `withStaticSitePrerequisitesV1`; its focused handoff was integrated while retaining the live exact plan and site receiver checks. The scheduler backend now forwards its already-held static dependency outcomes through `staticPrerequisiteOutcomesV1`.

The first rerun passed the positive producer and site route, then exposed a stale negative-test error string: the current artifact group correctly rejects a missing member with `Exact artifact generation members required`. After correcting the assertion, run `20261228T122539437Z-44304-ubl5v0` passed one held integration test with 17 assertions, including seven artifacts, a complete site group, missing-member rejection and producer failure cases. The backend imports successfully in run `20261228T122610022Z-46114-4k48n2`. No compiler or heavy build ran.
