# Shell fault notice linkage

The active drawing-plane component imports ShellFaultNotice with boundaryId, fallbackLabel, message and onRetry. The fault-boundary owner lacked that export, so this was a real module contract failure rather than a parser error. The owner now exports the shared accessible notice and uses it for the ordinary ShellFaultBoundary fallback; the specialized GPU notice stays unchanged.

The notice fixture checks alert semantics, supplied text, optional retry and callback, with JSDOM as an independent parser. The existing GPU fault suite and new tests passed 21/21 under Vitest/jsdom (20261226T213827995Z-91138-8wvuso); jsdom printed its existing unimplemented canvas warning. Runtime preflight traversed 2,004 modules and reported only two document-archive missing files owned by another worker, with no ShellFaultNotice error (20261226T213852937Z-93382-eqvp47).
