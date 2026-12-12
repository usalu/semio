# Result WKR (12/11 21:35): per-worker fault triage after flight 49

Evidence: `repo fleet status` 21:26-21:30, `/Users/Shared/semio-store/v1/origins/<origin>/` (ready.json, ready-log-*, collect-last.json, attest.json, retired.json, newer-code.json, sidecar-code.json). Worker trees were not inspected (no path to them); causes marked "inferred" are from code plus logs.

## Classification

| Worker | Fault | Class | Cause / action |
|---|---|---|---|
| m14 | native `ENOENT lstat .cache/b/d/m/j` | (a) fixed | `prepareBootstrapWorkspaceV1` only dropped a managed `node_modules` link whose target was gone; a link that still resolves into the dependency store but into another (stale) generation fell to `realpathSync(namespace)` on a namespace that was never provisioned (m14 disk facts list no `.cache/b/d/m` mount). Now every managed link inside the dependency store that is dangling or not in the current generation is dropped. WSF's dangling-only fix was too narrow; m14 also still runs pre-WSF code (replica-catching-up). |
| m10 | repo-mcp `EACCES lstat ◻️2d/.../🦀️rust/Cargo.toml` (also canvas `🦀️rust/{Cargo.toml,node_modules,🧪️execution}`) | (a) heal + diagnose, root cause (b) unproven | Only children of two `🦀️rust` directories fail, `readdir` of them works, so the directory has read but no search bit (inferred). The stable-tree walk refused the whole snapshot (and the live-tree fallback hit the same walk). Now an EACCES/EPERM on lstat/readdir heals the nearest owned directory without owner read+search (`chmod |0o500`, once, retried) and otherwise raises the error with directory mode and owner. What set the bad mode on m10 is not found in our replica/materialise code (file chmods only); if the heal does not clear it the new error text names the culprit. |
| m11 | stage-failed attempt 212 | (b) now | Not compile errors any more: `run needs 2048 MB, machine can give 727 MB above its 3276 MB floor (16 GB, 12.4 GB held by other applications)`. Plus disk 8.8 GiB with images holding 123 GiB. |
| m16 | disk 0.5-1 GiB, no record 20.6 h | (b) + structural | Readiness supervisor stopped beating at 00:55 inside `disk-collecting` (swap 38 GiB, memory guard); frozen boot (< v16) ignores directives, so the install cannot reach it. Its last collections: 00:33 freed 0 (host free 3.2 -> 2.1 GiB), 00:53 failed exit 1. |
| m17 | disk 2.3 GiB, offline | (b) + structural | Memory danger (799 MB free, swap 17.9 GiB), supervisor silent since 18:43. Collection 18:24: host free 3.5 -> 1.6 GiB. |
| m18 | disk 4.1 GiB, swap 32 GiB | (b) + structural | Last collection 02:17 freed 0. |
| m02, m06, m07, m08, m12, m19 | unchanged errors | (b) stale code, nothing new | m02/m08 vitest captured path: not reproducible in the current tree (WSF), worker runs an older mixed replica state. m06 launcher shim and m08 `rules.bulkyChildren` undefined (schema from an older snapshot, current schema has `bulkyChildren`): replica lag, mixed tree. m07 UCF: flew in 42, worker offline. m12: old native `repo` prints usage and exits 101 on the tool probe; the probe already appends the first stderr line, so it needs the new native binary on the worker (offline 15 h). m19: `semio-framework-repo-cli` E0382 is already fixed (`self.request.clone()` at run/🦀️.rs:235), log is from 12/08. |

## Why cache GC did not free disk (all disk-short workers)
GC does run on workers: the readiness supervisor requests a `cache-images` collection itself (`collect-result-*.json`, requester = the worker) and the healer has a `collect-disk` action. The collections end with `oversize-image-remains` (m18, m17, m11, m02, m15, m12) or fail (m08, m06, m16) and net host free is negative on m17 (-1.9 GiB), m11 (-1.0 GiB), m18 (-0.2 GiB). The reasons recorded in the results:
1. rust and products images are kept `(journal)`: their journal holds `persistent-state` (the machine state image, `💾️state`), and whole retirement is by design never admitted then (`nativeRecomputableRetirementVerdictV1`). Evicting inside an image above macOS's 32 GiB unmap limit returns no host blocks (m17: `fixed.dmg did not give back a 256 MiB test file`), so these images only grow (m11 rust 61.6 GiB host bytes, 123 GiB of images on a 228 GiB disk).
2. dependencies image: kept because a live `node_modules` link points into it. The relink-and-retire path (`cache-gc/🔁️relink`, cap 12 GiB link target) is newer than the code that produced these results (they print the plain "linked" fallback line), so workers on current code can retire it; not verified on a worker.
3. m08/m06 collections failed on mixed/stale trees (schema without `bulkyChildren`; tool registry `.semio-ready` incomplete after repair).
4. m16 and m17 supervisors are not running code at all (frozen/starved), so no collection runs.
Not changed by me: relaxing the persistent-state rule is a design decision (data loss risk for the machine state image), and the image layout (single `r/s/d/fixed.dmg` above 32 GiB) needs a retirement the journal refuses. Recommendation (follow-up lane): make the machine state image retirable with its parent when it holds only recomputable fleet state, or move it out of the rust/products images; until then disk-short Macs need the operator step below.

## Done
- `launcher/📥️install/🔗️workspace.mjs`: managed link into the dependency store that is dangling or in a non-current generation is unlinked (store-wide `inside` test), foreign links still refuse.
- `launcher/📥️install/🧪️tests/🟦️.ts`: stale-generation case added to the managed-link test.
- `📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts`: `healDirectoryAccessV1`, `readHealingV1` around the walk's lstat and readdir (owner read/search heal once, otherwise error carries directory mode/owner/uid).
- `churn/🧪️tests/📸️snapshot/🟦️.ts`: new test (directory chmod 0o444, observation succeeds and restores mode, foreign/unhealable returns false).

## Verified-by
- `repo test-file` install tests: 10 pass, 0 fail (incl. stale-generation case).
- `repo test-file` churn snapshot tests: 11 pass, 0 fail (incl. heal test, skipped as root/Windows).
- Not run: `repo typecheck` of the two edited files; nothing exercised on a real worker (m10/m14 trees not inspected).

## Not done
- No change to the persistent-state retirement rule, image layout or worker supervisor stall (see above).
- The Rust twin of the snapshot walk (`📸️snapshot/🪟️copy/🦀️.rs`) was not given the heal.
- INSTALL REQUEST (WKR): `🔗️workspace.mjs` (native bootstrap seed path, consumed at the worker's native stage via replica) and `churn/📸️snapshot/🟦️.ts` (TS implementation, via replica + sealed implementation promote); no native binary or daemon change.
