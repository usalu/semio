# Browser acceptance and large reload trace

Against retained prototype site-q4 at 127.0.0.1:6291, the existing journey passed open-en, ops-en, ops-de and a11y-en. The opened two-page fixture was edited, incrementally saved, independently read and reopened. Both locales passed page insertion, navigation, rectangle, text and rotation, independent PDF read and reopen. Accessibility covered headings, named tree rows, visible keyboard focus, keyboard reorder, expand/collapse, drag reorder and persistence. No unexpected console errors were reported.

The iPhone 13 touch-en journey passed open, edit, save and reopen with independent content verification. Its first run timed out because the helper tried to select the Text layer behind the open Command panel. The journey now uses the generic action helper so it can validate the saved file without selecting the obscured tab.

Current source contains paged command parent decoding and a paged typed snapshot receiver. The admission error observed on q4 is emitted when the history length is zero, so it alone does not establish a missing receiver. Exercise both parent fields around the 1 MiB inline/paged threshold, including mixed ownership, and repeat large browser reload on the freshly compiled component.

Fresh candidate on 6293: 3m and 8m reload failed with the original 2048-page command ingress bound. Both input PDFs opened and accepted an edit; stored binary archives were 9,356,968 and 25,561,628 bytes and retained their sizes across failed reload. The first console error was `command ingress exceeds 2048 pages`.

Fresh host with browser paged routing on 6292: 3m opened and edited; the 9,355,792-byte stored archive stayed unchanged across reload. Reload failed after 6.24 seconds. The first console fault was `original-turn.semantic OwnershipLimit: encoded archive exceeds the persisted wire authority`, followed by actor loss. It reached the dedicated receiver, whose explicit limit was 8 MiB total, 8 MiB Pack, 4 MiB SPR. This receiver now takes the shared 128 MiB archive limit and refuses an excessive Begin without mounting an intake; a combined guest rebuild is required to validate the change.

Fresh 200-page sweep: all pages were independently confirmed numbered in the pre-reload PDF. Reopen took 205,911 ms and Save after reload timed out at 240,000 ms. The scoped thumbnail reconcile reported 8,393,982 bytes against an 8,388,608 byte surface limit.
