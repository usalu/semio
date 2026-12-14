# PDF Launcher and Canonical Lock Handoff

13 December 2026 at 23:00 UTC

## Launcher

Installer `20261213T225141266Z-21780-zj66tw` compiled the repaired native capacity ledger and the replica daemon. It then failed because the CLI already expects a typed unreachable-memory refusal, while the admission layer converted that condition to bilingual text. The admission layer now returns that text with the requested and grantable memory values. The existing CLI writes those fields for callers that resize their next request. Queue cleanup failures still retain their own error path. The shared-fixture Rust test now checks the typed values as well as the diagnostic and queue cleanup. Its native test run is pending the launcher.

The source and test preimages and postimages are in `~/.local/share/semio/replica-recovery/pdf-launcher-typed-capacity-refusal-20261213-2257.zip`, SHA-256 `140e28764562c469b2c3849cca87ad579158c03d8d59d9b8e76c8a9ab4186ebd`. The current replacement installer is `20261213T225820069Z-37753-jnsm99`. Its installed Cargo probe is `20261213T225845615Z-38670-81vt7u`. At 23:03 UTC, the replacement build emitted compiler artifacts for the updated admission crate, the capacity command that previously could not compile, and the replica daemon. Launcher publication still needs a successful installation result.

## Canonical lock closure

The first full-lock waiter was stopped before it could start Cargo. The real ticket stage prefix is 129 UTF-16 units. One affected lock in the read-only live dependency audit projects to 281 units under that prefix. An input dependency does not establish that Cargo will change the lock bytes, and the lock contains neither the legacy aggregate nor the new declaration.

The replacement full-lock run `20261213T230009763Z-41555-76yu2e` waits for the four-root graph and uses the repository's own lock planner on its managed overlay. For affected paths that exceed the path budget, it resolves the lock in that short overlay and verifies the bytes match the live lock. A new or changed over-budget lock stops this run before full lock publication. The check reserves space for the atomic write suffix, and all staged live preimages are verified before and after the full lock operation. Fixtures exercised the same-byte, changed, and new-file cases in `20261213T225950003Z-40902-k6s8bp`; a separate fixture proved that appeared and changed peer files are refused.

The retained diagnostic overlay exercised the official lock planner in `20261213T225932541Z-40373-s345ts`. It found 242 regenerations, zero removals, and one projected over-budget lock. The final preflight also verified the overlay's candidate bytes and emitted the expected machine-readable record in `20261213T230107279Z-43887-mw4fxl`. The canonical run must repeat this on its own overlay. At 23:00 UTC, the installer and each dependent run had a live process, and the retained preview returned HTTP 200.

## Official verification

The diagnostic graph and browser capture are `20261213T225848011Z-38765-2bsnf3` and `20261213T225852707Z-38947-rw5fid`. After diagnostic browser acceptance and a complete canonical lock run, use `repo land check` and the guarded canonical land. Request a fresh issuer-managed cut with `SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype --source-cut` and record the issued digest and official live origin and instance.

Verify the grouped publication for the exact cut with `verify-official-pdf-source-boundary.py`, then use the exact module, instance, product fingerprint and completed connected report for `acceptance.ts gates e2e`. Both locales need browser-received editor-core evidence, along with Source cancellation and edit/export round trips. The retained preview remains available while that chain runs. [Standard launch gate](pdf-standard-launch-gate-2210.md)
