# Hydration Fold Quote

The supervised Play build failed because the envelope handoff called `turn_quote_verdict` without its new `quoted_items` argument. That handoff declares a one-item grant and records one copied item. Passing `1` preserves the existing single-step quote, matching the adjacent original-fold handoff and allowing the verdict to compare its step count against its quoted count.

The focused repository Cargo release check for `semio-os-store-document --lib` passed in run `20261212T160226388Z-70461-j3pp3k`. The repository ingress ran its required source generators first; its compiler jobserver grew beyond the requested one token while retaining the admitted 2 GiB compiler budget.
