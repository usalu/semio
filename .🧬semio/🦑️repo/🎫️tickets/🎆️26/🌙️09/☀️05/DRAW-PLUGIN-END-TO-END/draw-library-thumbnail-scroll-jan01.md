# Draw library thumbnail read admission

The library now keeps each mounted row’s two-read limit across viewport exits and re-entries. While a row is outside the viewport it releases the displayed blob URL, stops receiving document changes, and cancels retry timers. In-flight reads continue to occupy their slots until they settle. Re-entry coalesces work to the latest revision. Previous visits cannot allocate a picture or replace the current one. A library or document change also prevents the first render in the new scope from exposing the previous picture.

The shared JSON sequence covers rapid re-entry, out-of-order settlement, and stale completion. An independent SQLite query derives the maximum outstanding reads from the sequence. A mounted React test also observes the first commit after swapping libraries with a shared document ID and checks exact blob URL release.

| Check | Result | Managed run |
| --- | --- | --- |
| Visibility sequence before the change | Reproduced six reads with two outstanding slots | `20270101T112251499Z-93996-dde8d9` |
| Library stack and component tests | 113 passed across six suites | `20270101T112403892Z-1306-891bcv` |
| Actual browser scrolling | Chromium and WebKit each passed eight viewport transitions, stale settlement and exact blob URL release | `20270101T112820583Z-32594-7ri9jn` |
| Whitespace check | Passed | `20270101T112623167Z-17045-oyq4tv` |

## Catalogue invalidation bursts

Eight notifications during the first pending catalogue read launched nine concurrent read pairs before the change. Subscription-driven refreshes now keep one pair in progress and coalesce all intervening changes into one trailing refresh. Kept and deleted reads retain custody until both settle. Mutating actions and explicit retry retain their existing direct refresh path. The fixture sends eight, five, and zero notifications across three read pairs, checks exact cadence against SQLite, and verifies that the final name is displayed.

The focused reproduction failed before the change in `20270101T112921618Z-39480-t7n4jt`. The updated library stack passed 114 tests across six suites in `20270101T112947491Z-42155-zmstdv`. The real browser thumbnail sequence also passed again in Chromium and WebKit in `20270101T112947496Z-42153-ndm8ga`.

The release source policy already includes the library component. Native producer `20270101T103925219Z-15475-hldray` remains in managed memory admission. The frontend build, signed browser acceptance, and Pages promotion remain chained to it. The Pages checkout still contains the previous preview. The redundant full Cargo metadata request was interrupted with exit code 130. The native regression and producer continue independently.
