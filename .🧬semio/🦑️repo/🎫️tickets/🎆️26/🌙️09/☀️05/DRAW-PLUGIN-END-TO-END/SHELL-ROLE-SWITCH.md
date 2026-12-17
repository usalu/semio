# Shell Role Switch

The loaded PluginWasmHandle and channel adapter expose no `switchAppRole`; its only references were in the shell switch hook. Removed the unreachable in-place wiring and its unsupported role capability claim. Document switches use the existing archive transfer, successor creation, and retirement path. The reusable switch gate retains its independent in-place interface.

A focused successor-path test passes (1 passed). Running the wider overlapped-surface suite yielded 16 passes and 3 failures in pre-existing tests: two expect a prepare port no longer called by the gate, and one calls the absent `sameDocumentArchiveV1` export. Repository typecheck and test-file were cancelled while queued on a shared source snapshot. The ticket-local Vitest config restricts the suite to its original test folder.

The three suite failures were stale expectations: the switch gate has no `prepare` port and its actual contract quiesces before creation, then unseals after a failed `createInstance`. Tests now assert those same safety outcomes through the real ports. The nonexistent `sameDocumentArchiveV1` export test was removed; the overlapped preparation fixture exercises the injected archive comparator, recapture, reconciliation and release behavior. The full isolated overlapped-surface suite now passes: 18 tests.
