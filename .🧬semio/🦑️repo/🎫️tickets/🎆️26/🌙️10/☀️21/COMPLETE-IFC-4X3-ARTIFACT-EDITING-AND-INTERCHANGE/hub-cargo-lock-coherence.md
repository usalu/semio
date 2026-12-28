# Hub Cargo workspace and lock coherence

The scoped Hub workspace is `🌎️hub/Cargo.toml` and `🌎️hub/Cargo.lock`. The repository owner `cargoMembershipFindingsV1` over the admitted workspace inventory reported no Hub membership findings on current source (receipt `20261227T061537532Z-42461-zii210`). No workspace membership edit is indicated by that check. The repository global `workspace:deps-cargo-lock` target synchronizes all Cargo lock owners and is broader than this assignment.

A scoped, no-compilation lock operation is supported by the public owner: `repo cargo --store=isolated --configuration=prototype -- update --workspace --offline --manifest-path 🌎️hub/Cargo.toml`. The first MCP call timed out after 300 seconds without a result. The public CLI retry (receipt `20261227T061400192Z-39935-zc2m8r`) is waiting for its 512 MB tool-query capacity grant; the memory warden has suspended new starts. It has not reached Cargo. No direct Cargo call, lockfile hand-edit, force, registry mutation, or heavyweight compilation was used.

Before the request, SHA-256 of Hub Cargo.toml was `7daad00d7fc4084087cce81b7e7a2fc47130534c492239ee16ea390e59e819dc` and Cargo.lock was `5ece959503eb151c3903cd67d5a3f6171d0d5d02e433d405f54c3640d8aba1e1`; both matched after the timed-out MCP request. Once the admitted CLI completes, compare manifest and lock, check cargo lock consistency through the same owner, and inspect any unrelated version or dependency movement before accepting its output. The release gate’s stale lock is not yet resolved.

The CLI retry was cancelled through its owned process after extended capacity wait; receipt ended 130 without reaching Cargo. Post-wait Hub manifest and lock SHA-256 remained exactly the baseline values above. There is no outstanding writer from this attempt. Retry the same scoped owner after capacity recovery; then run the repository lock gate and review any changed rows.


## Memory admission and peer check

Read-only repository capacity history recorded a warden danger hold triggered by compressed memory: 7,851 MB compressed, 6,923 MB attributed to owned work, rising 1,978.7 MB/min; host available was 2,951 MB and swap used 2,755 MB. A separate checkpoint recorded pressure and 30 MB/s swap activity. These are separate observations and process-tree measurements must not be added together. The main active graph-plan reservation was 4,995 MB; the repository graph host was making progress. At the later calm observation the warden reported no currently suspended processes; cumulative suspend/resume counters do not establish active suspensions. Normal completion of the graph owner and voluntary release of unnecessary work through its owning lifecycle are the safe relief; no process or control was changed.

Authenticated fleet reads on reachable g1-m08 and g1-m17 returned Hub manifest SHA-256 `e51de1ecdf56215786bf74ce43d3a4f120adfa0a8021d45b07d4ff40b9070b45`, different from the local `7daad00d7fc4084087cce81b7e7a2fc47130534c492239ee16ea390e59e819dc`; the gate refused the oversized lock read. Neither peer supplies a verified matching workspace and canonical lock. No peer lock was copied.

The managed offline Hub-only retry receipt is `20261227T062039940Z-50146-y4yiyl`; it is waiting for its 512 MB tool-query capacity admission. At last read the local manifest and lock remained at baseline SHA-256 `7daad00d7fc4084087cce81b7e7a2fc47130534c492239ee16ea390e59e819dc` and `5ece959503eb151c3903cd67d5a3f6171d0d5d02e433d405f54c3640d8aba1e1`, respectively. No lock regeneration or Cargo test has been established by this queued request.

A subsequent sample returned the warden to `danger`: 2,944 MB available, 2,457 MB floor, −1,138 MB computed headroom, seven waiting requests. The retry continued waiting for host recovery; it has not started the lock update.

The managed offline Hub lock-only retry completed successfully, exit 0, receipt `20261227T062039940Z-50146-y4yiyl`, adding three workspace packages including Draco. The Hub manifest remained `7daad00d7fc4084087cce81b7e7a2fc47130534c492239ee16ea390e59e819dc`; the regenerated lock SHA-256 is `1831c4f759c308ae563ee9c4871c43a7d34a7c2ea861289c65d3c973eecbf595`. Normal readiness and release checks remain with the release owner.
