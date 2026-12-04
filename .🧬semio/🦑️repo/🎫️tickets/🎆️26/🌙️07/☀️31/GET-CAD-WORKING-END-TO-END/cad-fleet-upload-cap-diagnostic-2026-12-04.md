# Linux fleet preflight upload diagnosis

The prior preflight stopped during upload with HTTP 507. Its typed fleet fault ended after the first physical free-space figures. Repo's content client limits response reasons and the remote-operation wrapper imposed a second 200-character limit on the combined message. A cache host can reject an upload based on its content cap even when the partition reports space above the hard reserve. The previous truncated response did not distinguish those cases.

The client now preserves up to 512 characters of an HTTP 507 reason, and the typed fleet-storage fault preserves that bounded response under the existing remote-operation tail limit. Other refusal limits and admission policy remain unchanged. The capacity-reason test failed on the old bound. Four focused tests then passed with 14 assertions. An independent SQLite result demonstrated the cap sentence would be lost at the old wire ceiling. Scoped whitespace checks passed and Repo's replica accepted the changed-path hints.

The previous Linux watcher ended without submitting a browser test. Its successor will run the same real preflight when the authenticated cache and worker pass the existing gates.

Owner PID 38831; awaiting an accepted write from the advertised fleet cache.

This change preserves the evidence from the next attempt. It does not claim that the earlier refusal was caused by the cap or that the next upload will succeed. The last Dev observation showed the graph worker requesting more memory after its second resize.

### Full live Linux refusal recovered

The retry returned a typed `fleet-store-full` fault and exit 2 before a worker verdict. This time the full English capacity detail survived both client layers. At the refusal, effective free space was 9.91 GiB against a 9.91 GiB reserve and the cache host held 11.48 GiB against an 11.25 GiB active cap. The largest holder was 7.56 GiB in live cache pins. The holder ID matched serving cache PID 23105 in the independently observed role record. It is the cache's current owner, so the result does not justify removing its pins or treating them as leaked. No Linux browser command was submitted.

The read-only local source-snapshot preview also terminated with exit 137 after reaching its scan and left no JSON result. It cannot authorize reclamation. No cleanup mutation was performed.

### Retry tied to the exact Linux upload fault

The old Linux waiter used the first recovery cycle's zero-write baseline on every successor. The new option reads the exact predecessor's typed terminal upload fault and the single authenticated cache sample logged before that preflight. It rejects a memory refusal, missing evidence, or any predecessor that reached the browser submission. It then uses the usual current storage and signed worker conditions but requires new accepted writes relative to the selected predecessor.

The previous Linux upload baseline was 31,492 accepted writes on the 17:47:26 UTC cache epoch, sampled at 18:01:39 UTC. The successor was started only after the previous owner was verified dead. All 16 recovery harness tests passed and scoped whitespace checks passed.

Owner PID 70096; awaiting an accepted write from the advertised fleet cache.

The new live sample at 2026-12-04T18:06:24.279Z reported 79,140,630,528 backing bytes free against 79,573,006,745 reserved and 2,564 accepted writes in the current cache epoch.
