# Draw multi-tab writer admission and Library Undo

Closing an opening drawing now cancels its pending writer admission. If the persistent epoch transaction has started, the browser keeps the writer lock until it settles. A per-document admission lock also prevents forced takeover during that transaction, and the original tab never reports editor access after cancellation. A cooperative takeover request receives Busy until the current owner has a durable epoch.

Two deterministic cases failed before the fix in `20261230T093541188Z-69982-yludkp`. Closing before Web Lock admission still granted the abandoned tab editor access. Closing during a delayed epoch write allowed both tabs to report editor access. The third case verifies that a silent requester cannot force takeover while the epoch write is pending. The neutral fixture was cross-checked against SQLite exclusive ownership. The full Browser Store unit run passed 168 tests and 877 assertions in `20261230T093739574Z-68432-t5dq37`. These tests use a controlled Web Lock implementation. They do not prove an IndexedDB epoch overwrite or a real-browser outcome.

Draw's Library now clears a local Undo after another actor restores or permanently deletes the same document. Unrelated external changes preserve the Undo. Seven mounted cases passed in `20261230T093554141Z-473-dfhedk`. See [external Library Undo](library-external-undo.md).

Both production modules were already required by the pinned Vite source policy. The candidate manifest is absent. The native and frontend producers, stage, pinned browser acceptance and promotion receipts are still live, and the Pages checkout still contains the prior preview.
