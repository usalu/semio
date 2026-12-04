# Indexed Commit Close Quotes

The indexed collection committer now selects the original vector begin-close demand before its close begins, and exposes the work quote corresponding to the selected field, retirement, vector, or terminal action. `advance_pending` exposes pending advance custody so callers can defer starting closure.

The actual source-extracted quote methods passed `audit-indexed-close-quote.py` against independently configured shaped child states, including the original-vector begin/close transition, field and retirement selections, terminal work, and pending route refusals. `audit-indexed-commit-typed-shape.py` compiles the entire actual committer against shaped framework interfaces. These tests are not a full framework build or an issued Store/receipt lifecycle.

A pending advance or close cannot be freshly quoted: callers must retain the original admitted grant/work and recover its original invocation. `begin_close` still has a void signature and does not reject an advance in flight; callers must check `advance_pending()` before calling it.
