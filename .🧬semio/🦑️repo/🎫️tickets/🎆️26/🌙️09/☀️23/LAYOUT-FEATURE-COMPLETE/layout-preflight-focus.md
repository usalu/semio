# Focus a Preflight issue after an edit

A delayed Preflight row could hold a frame ID that had been deleted while its page still existed. The command found the page and framed it, then still queued selection of the missing frame. A race between row rendering and deletion could therefore clear or redirect an unrelated selection through the host's replace action.

The command now uses the same resolved target to choose whether it emits selection and to choose its framing bounds. It borrows frame sources and uses effective inherited bounds. It tries the named page once, then searches the remaining pages in document order. If only the named page survives, it frames the trim without a selection effect. An absent frame and page still produce the existing coded fault.

The neutral seven-case fixture covers a local frame, a frame on another page, inherited geometry, page-only issues, deletion, and complete absence. The actual Rust decision functions disagreed with the independent SQLite lookup on the stale frame before repair in `20261228T125420234Z-92160-2mh8z8` and passed all seven afterward in `20261228T125448867Z-93024-om6nfd`. The real editor test consumes the same fixture. Its mounted build and browser check remain pending.
