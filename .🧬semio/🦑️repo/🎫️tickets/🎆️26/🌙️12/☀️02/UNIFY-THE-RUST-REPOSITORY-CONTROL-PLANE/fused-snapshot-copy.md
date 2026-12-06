# Cold Snapshot Copy and Digest Fill

## Baseline and change

A clean destination on the held `08036a712e99` repository Source contained 2,556 files. The initial prior-code capture spent 743.5 ms copying regular leaves and 245.6 ms reopening them for digest fill. The subsequent directory clone took 607.7 ms. For the larger registered checkout, the roughly 304-second cold capture and clone covered around 184,000 entries. The scoped measurements here do not predict that checkout time.

The bounded private copy worker now reads SHA-256 from the staged file descriptor after the clone or transfer. The portable transfer is limited to the length of the opened source. Before publishing, the worker checks the source descriptor, source name, destination parent, staged file stamp and owned staging name. The existing macOS clone-by-descriptor remains the first choice. The snapshot owner accepts the fingerprint and digest together and uses the existing digest reader for entries without an authenticated copy result. The request keeps the existing 1,024-file limit, path and ownership rules, and interruptible transfers. Each file keeps the checked parent traversal so staging and publication remain tied to the intended destination directory.

## Matched macOS capture

Six interleaved normal acquisitions used the same held Source and a fresh destination every time. The central result is the sum of the copy and hash-fill phases in each sample. Each new run supplied 2,555 digests directly and the existing owner handled one fallback. Independent Python SHA-256 verified all 2,556 source and snapshot file pairs, their executable classification and the sorted closed-manifest digest on both actors. All six acquisitions produced the same digest, `sha256:3c4253e2ee74b0d25be0ff6edae4482b5f9862c41ffef6a789bb5949442f1be1`.

| Phase | Separate copy and hash median | Fused staged-file hash median |
| --- | ---: | ---: |
| Copy plus hash fill | 1,109.8 ms | 862.9 ms |
| Separate hash fill | 260.5 ms | 11.0 ms |
| Cold acquisition including lane clone | 2,204.1 ms | 1,844.8 ms |

The combined targeted phases fell 22.2% on this source and host. The acquisition times include enumeration, the capture backoff and the lane clone. Both variants use the same test hook for resource linking.

## Correctness and scope

The prior worker produced only fingerprints and failed the new digest oracle. The frozen macOS CLI `f8feba135ca6334015c0e7045c407b5bd06617ac43a90704575ee4e6113319bc` passed six physical and acquisition tests with 195 assertions, including empty and multi-block files, modes, links, bounded root refusal, cold manifest parity and zero warm copies. Two Rust fault tests refused a substituted temporary name and same-size edits with the old timestamp restored to the source or staged file. Previously published output stayed intact and an ordinary retry returned the correct digest.

SIGTERM during active publication exited 130 in 1.85 ms with three complete files and no private stages or partial response. SIGINT during a held request exited 130 in 20.17 ms with empty stdout. Managed strict TypeScript passed all four authored roots without diagnostics. The locked physical source audits passed macOS ARM64, Windows x64 MSVC and Linux ARM64 musl. The copy and cancellation executions were measured on macOS.

[Exact materials](fused-snapshot-copy-materials.txt) · [Matched phase runner](profile-fused-snapshot-copy.ts) · [Independent fresh-capture oracle](verify-fused-capture-oracle.py) · [Cancellation fixture](verify-fused-copy-cancel.py)
