# afu14 - "Unauthorized: Unauthorized" failing Nx tasks of the puzzle3d activation

## Where the 401 comes from

- The text `Unauthorized: Unauthorized` is not produced by repo code. It is the error text of Nx's own native HTTP remote cache client (`HttpRemoteCache`, Rust, `nx.linux-x64-gnu.node`: format `Unauthorized: <response body>`), so the answer came from the cache server the Nx process talks to: the loopback single-flight front (`remote-cache/nx/single-flight`) in front of the fleet cache at `192.168.178.70:6094`.
- The failing tasks (`framework-plugin-web:support`, `framework-canvas-font-assets:build`) run for about ten minutes, then Nx stores their result into the remote cache. The store (PUT) and the CAS routes passed any upstream status below 500 straight to Nx. The fleet cache answered 401 (this machine's fleet identity is not accepted while the shared store `/mnt/semio-store` is not mounted, "scheduler 401"), so Nx treated the successful task as failed. The later errors (`Original process admission closed - first failure: Unauthorized`, `Bounded live graph reader admission required`) are the consequences: the first failure closes the original process.
- The front already told "Single-flight is unavailable ... tasks run locally on a miss" (claim refused with 401), but the upload path ignored that verdict. The verdict that routes Nx through the front can be a cached "accepted" verdict from an earlier probe, so the front is used although the cache now refuses.
- It is not a local credential: the coordinator/resident token, the Nx authorizer bundle and the session tokens were not involved (no local 401 source on this path), so nothing was repaired on disk.

## Fix

`🧶️nx/🚦️single-flight/🟦️.ts`: a 401 or 403 from the fleet cache (claim, read, upload, CAS) marks the front as denied for the rest of the run: uploads are accepted and dropped (`dropped` counter), reads are misses, no further upstream request is made, and one bilingual line (new message `denied`) is reported. The remote cache is an optional accelerator and never fails a task.

## Test

`🧶️nx/🚦️single-flight/🧪️tests/🟦️.ts` (`test.each` over the language-agnostic fixture `🧪️tests/🚫️denied/🔣️.json`: 401 and 403): read misses, upload answers 200, exactly one `denied` event with en/de text, no upstream call after the denial. The existing read-only-token test now expects `denied`.

## Proof

- `repo run semio-framework-canvas-font-assets:build --language=en`: exit 0 (log afu14-font2.log); the front printed the new en/de line (HTTP 401) and carried on locally.
- Seal promoted with `SEMIO_REPO_SEAL=promote` (snapshot bc31aaa7ab3d); the single-flight suite is green (17 pass).
- Activation `activate-puzzle3d-react-prototype --parallel=2` (afu14-act3d.log): no `Unauthorized` any more (0 hits), 30 tasks succeeded. It failed after 135 min on a different cause: `@semio-tech/puzzle-plugin:wasm:prototype` (126 min) was cancelled by the host memory warden (bun `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📜️script.ts wasm` used 10027 MB of its 6900 MB grant; pressure danger, trigger swap-ceiling), which also failed `semio-hub-puzzle-component:component`.
