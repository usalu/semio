# Wall opening creation and same-owner text drafts

On the exact R269-post virtual package, wall #16 has a typed but unapplied Name. Creating a valid opening keeps the same selected host but silently resets the Name to `Demo Wall`: Chromium red `20261229T230719842Z-67399-qsrojf`.

Ticket-only `ifc-opening-name-draft-overlay.ts` exports `source`; SHA-256 `36a9fe3f2eae8961c343a63e3ffad8306eb15b050ac24fccff0edbaeadd7fc30`. R269 app pre `862610c21a44fc49a4ce22520be0c09383962f17fcfed342266610f15e5a76ab` maps to `6c27ed7732cb9b4af608efb1d09ed00a30808ae9783945bcc04344779646cb79`. Ordinary source was not edited.

The bounded candidate is limited to creating an opening on the same host and retains the selected text field and draft only when old and new selected owner type and field index, committed value, editability and optionality match. It leaves the opening edit and new-owner branches untouched. Geometry publication currently invalidates property and geometry inspection indexes, so retaining their drafts is a separate unresolved boundary; this candidate does not claim to solve it.

Exact package `🗑️generated/opening-name-draft-a` inventory `cc90ee2f5b522b2e6143267b0954a056e1b810f87a06754abaf3553b4ed8d4bd`. Strict `20261229T230826338Z-70008-prm7iv`; Chromium `20261229T230919626Z-72783-sajfzv` passed 4 tests / 24 assertions covering Name and Description, retained host selection, navigation Keep, exported opening with unapplied draft absent, subsequent text commit, and existing clean property/opening form submits. Case `ifc-opening-name-draft-browser.test.ts`.
