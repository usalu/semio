# Adopt-mode native install capacity

PID 55269 used the declared `SEMIO_REPO_INSTALL_SOURCE=adopt` while the readiness log announced the sealed fallback to published green adoption. Its literal `repo-mcp:install` target still qualified for the top-priority install path. The current install entry calls the frozen release owner without a replay argument.

The install source value alone does not establish that the release owner cannot compile. `🟢️green-generation/🟦️.ts:18–19` enables replay for `sourceAdopt`. `📦️release/🟦️.ts:231–243` can accept a replay while in that mode, verifies the exact held checkout digest, and calls the frozen release compiler before dispatching adoption. The current installer task does not pass a replay, but the release API deliberately allows it. Green adoption itself verifies the existing artifact and refuses a missing or incompatible release under `sourceAdopt`. Its heal port waits for a separate, independently admitted fleet healer. Those facts establish no local compile for the current ordinary entry without replay, but they do not justify repricing every request by the source string.

The live adoption later obtained capacity and exited with reference `07dabe96`: no compatible green generation for darwin-arm64 could be adopted following failure to promote the live tree. It compiled nothing. Forms was admitted immediately after waiting 1,991 seconds, and WGPU became the queue head without a priority mark.

The existing admission was preserved. A future narrow change would need a compiler-ineligible adoption contract, enforced at the release entry and preserved through dispatch, before it could lower the reservation. This audit launched no install and made no executable changes.

For live work, `repo scheduler prioritize` is the documented existing scoped queue action and can mark exact eligible waiters. It does not expand host memory. The earlier capacity audit's statement that `repo capacity` itself has no reprioritize command still holds.
