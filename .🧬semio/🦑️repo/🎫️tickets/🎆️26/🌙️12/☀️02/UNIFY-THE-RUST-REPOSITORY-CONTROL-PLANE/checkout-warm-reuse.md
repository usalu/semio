# Verified Warm Checkout Reuse

The registered release capture checks the last retained checkout with the installed release's physical Rust file observer before it stages any copies. It probes for the byte-and-executable-mode protocol through the issued Original. An older installation or a different checkout still uses the normal capture path.

The generation lock spans the live and retained tree checks and the holder registration. Pruning must take the same generation lock exclusively, recheck holders, and move a retired generation out of the published namespace before deleting it. Capture publication uses that lock as well. A warm hit requires the same selection, complete live and sealed rosters, byte and executable-mode hashes, literal links and matching directory paths. The live listing brackets both reads, catching edits while the retained tree is verified. Warm validation adds no content-based exception to the release compiler or prepublication verifier.

The existing canonical row digest remains unchanged. Directory-only changes require the ordinary capture path. It can replace an invalid same-digest generation only when no live process holds that generation. The cross-process test exercises prune contention while the observer holds the generation. The separate Python oracle recomputes row bytes and SHA-256 from the physical tree.

## Physical tests

All 21 maintained checkout tests passed on macOS with 184 assertions. They cover bytes, mode, new and deleted paths, changed literal links, selection, generated-link exclusions, directory-only changes, altered retained contents, cancellation, and a live edit while attesting the retained tree. The Cargo test compiles a sealed fixture while its live source changes. The test runner stages the exact authored module closure in a private case-sensitive APFS directory.

The registered source `04438eae90b063c713e2dfa95bddcc76454f7be1259ee17e3607666d4366cf65` published binary `6b157c1a1c70f6e1f08558b2cb315ca9d765439277ca6440860d24757370032b` with release receipt `ee25c3cdd79db25b53025dddf88367e0ea2e84b8328b26d73281838ac0b48b04`. The actual generation publisher installed this pair in an isolated HOME. The registered capture helper used that installation to reuse one real file and one link with identical digest, row bytes and physical directory inode. It reported zero copy attempts. The active older regular-user installation fell back to the existing one-copy capture with the same test inputs.

## Registered checkout at full size

| Capture of source `04438eae90b0` | Wall time | Files staged |
|---|---:|---:|
| Initial registered release | 113.782 s | 173,406 |
| Cold public reinstall with an empty HOME | 160 s | 173,406 |
| Warm capture with verified release and concurrent build activity | 211.239 s | 0 |

The warm probe exited 0 after checking 173,406 files, one link and 1,795,790,440 file bytes in each tree. The retained root inode and exact canonical row bytes were preserved. The production phase reported `withoutCopy:true` and the probe recorded zero attempts. The full harness, including roughly 31.6 s of admitted-queue wait and setup, lasted 247.883 s. The measured warm run avoided staging at the cost of more elapsed time than either observed cold run. These observations came from different concurrent workloads and do not establish an isolated throughput comparison.

The initial independent attempt acquired a normal 2,048 MiB grant but returned before capture when the volume dropped below its 12 GiB allowance for possible staging. The completed retry used the same normal memory admission with a process-scoped macOS sandbox. The kernel denied creation of temporary copy directories and all writes within published checkout generations, including retirement by this subprocess. An actual mkdir tested the denial before capture. The existing generation lock and holder directories remained writable, so the exact registered capture helper used its ordinary custody protocol. The active public installation kept its own permissions and continued independently.

The registered cut contains the warm reuse path. The current tested source has two follow-up protections for the Windows cleanup fallback and reading metadata during competing cold publication, plus the separate cross-process prune probe.

## Paired tree verification

The revised reader inventories both trees before either byte pass and confirms both afterward. It compares final metadata against the first inventories as it walks and avoids allocating two more complete maps. It also avoids constructing a second copy of the retained output rows. The live and retained byte checks use the same verified Rust worker on two separately issued subprocesses and drain each on failure.

The maintained 21-case suite passed with 186 assertions. The same-size adversarial write restores the exact nanosecond mtime after the live bytes were already read and while the retained bytes are being attested. The changed ctime still invalidates reuse. The freshly captured source agrees with the independent Python row oracle.

Both execution orders completed under standard 2,304 MiB admission, the same native binary and the same no-copy kernel guard. Each run checked both physical trees and returned the same digest, exact row bytes and inode without staging.

| Pair and execution order | Reader | Starting host load, 1 min | Capture wall time |
|---|---|---:|---:|
| 1, first | Paired | 9.61 | 192.482 s |
| 1, second | Registered | 7.39 | 141.843 s |
| 2, first | Registered | 4.72 | 155.798 s |
| 2, second | Paired | 6.83 | 156.349 s |

Paired inventory, byte checks and confirmation took 44.140 / 102.091 / 45.647 s in the first run and 40.394 / 77.182 / 37.420 s in the second. The first pair overlapped public release verification, and the second paired run encountered host load above 11. The tests show no reproducible wall-time improvement or speed advantage over cold capture. They verify the disk-write saving and bounded layer under two execution orders.

Metadata still took 78–90 s in these runs. The existing native bulk directory reader is a candidate for that work. Its current outer-snapshot identity omits change timestamps and link counts, and its traversal has a different scope. Reusing the native primitive would require a checkout-specific contract carrying the full physical stamps in addition to the complete file, link and directory roster.

The scoped TypeScript run reported no diagnostics in the checkout code. The complete run reported eight existing errors in adjacent Cargo capacity and graph modules. The physical checkout suite and both measured pairs exited successfully.

[Verification driver](verify-checkout-reuse.py) · [Capture probe](measure-warm-checkout.ts) · [Paired measurement driver](measure-warm-checkout-pair.py)
