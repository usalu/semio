# Worker reservation integration review

The requested Worker integration is not yet implemented. The staged receiver and settlement hook are individually tested, but do not yet bind a reservation to the actual ingress and operation birth. The Worker mount route remains disabled and the source files remain unchanged.

The action owner must be reserved synchronously at Worker ingress after checking the activation and exact original paint, before invoking dispatch. A per-action reservation must then be visible at the turn-effects registration site, where the actual child and operation identity are first known. Binding only from the returned result is unsafe: dispatch can register a start and subsequently reject, and the rejected result omits the start. The action dispatcher must expose the same immutable owner to turn effects even without a requested operation-completion notification.

The settlement stage supplies waitForSettlement for a known registered operation. Its rejected-reply path removes the birth and rejects the wait, so a post-start refusal must retain the reservation rather than call noJob. The implementation must separately prove that no operation started before releasing a refusal, retain failed settlement, and respect exact child and owner identity. Paint must be authenticated and related to the actual command target, not simply be any currently admitted mount. These requirements need integrated Worker tests, including close while queued, start then refusal, reply and terminal order, foreign paint, and same-ID reopen.

The existing reservation and settlement tests passed together: 12 tests, 73 assertions, run 20270101T061620522Z-82002-m2civu. They exercise stand-alone fixtures and the staged completion module, not a real Worker ingress integration.
