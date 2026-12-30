# IFC editor R234 release evidence

R234 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,550,427 bytes and have inventory `7a75ebc71634ac743b1e7cb318ffb5006452e824a999d957e7de481824f3fe4c`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

The native IFC4 inspector now authorizes an edit of a finite unitless IFCREAL single value on the directly selected occurrence after proving exclusive ownership. A real Nakagin rotation changed from 90 to 91, exporting exactly one edited native STEP record. Chromium verified invalid and shared refusal, Undo, Redo and draft replay. Owner tests exercised stale revision and cancellation. Stock Firefox verified original bytes after Undo and identical edited bytes after Redo. Independent WebIFC confirmed the Firefox download reached the correct occurrence and property with all 24,791 unrelated records unchanged. [Owner and transport evidence](ifc4-real-noop-candidate-report.md)

An equivalent authorized real leaves the revision, history, redo and draft untouched. Positive and negative zero retain distinct binary64 values. The session's existing 16,384-command bound still applies before edit authorization. A changed input is written with canonical STEP spelling, and a full Undo restores the original spelling. The native viewport now returns focus to the canvas when its progressive Stop control disappears while focused, and preserves focus that the user moved elsewhere.

| Verification | Runs |
| --- | --- |
| Exact progressive Stop focus reproduction | `20261229T192917264Z-14099-yu1328` |
| Composed strict TypeScript and independent package authentication | `20261229T193020412Z-15909-hl85jb`, `20261229T193030134Z-16125-5wpqds` |
| Focused exact Chromium, 8 tests and 67 assertions | `20261229T193038544Z-16269-o4cj2e` |
| Ordinary source owner and schema, 10 tests and 76 assertions | `20261229T193119646Z-17188-netxz6` |
| Guarded source install, ordinary build and ordinary TypeScript | `20261229T193101984Z-16777-j8xuqz`, `20261229T193111023Z-16978-i947kt`, `20261229T193111022Z-16977-w047ba` |
| Ordinary output match, stage, installed byte match | `20261229T193126335Z-17382-xyprsn`, `20261229T193130971Z-17487-cssvjq`, `20261229T193137884Z-17675-91b80o` |
| Stock Firefox actual native editing and independent WebIFC on its download | `20261229T193038542Z-16270-yey3x0`, `20261229T193126335Z-17383-4ryp6z` |

Complete exact Chromium passed 157 tests and 1,588 assertions across 124 files in `20261229T193101984Z-16778-yacj94`. Independent receipt verification `20261229T193439078Z-22790-70c589` confirmed case inventory `6853015792ede906fb517892d868ad5ce85d1087d16b432c884f74945cbd15ee`. Axe passed both languages at 390 and 1280 px before and after real edit admission in `20261229T193355067Z-21387-xeidiw`. The refreshed general German 390 px audit passed `20261229T193545715Z-24978-i4crbd`.

Stock macOS WebKit 605.1.15 drew 37,333 opaque model pixels, edited the original wall Name and completed its actual native download in `20261229T193615857Z-25975-yq9vou`. The host was rebuilt under registered cc `20261229T193453085Z-23188-a32o0j`, then pinned `89bfbeaa0604e99200552c7baec1dbf098880d55d9607155b37cedf679b419d1`. Independent WebIFC confirmed the downloaded native Name and 12-triangle solid in `20261229T193713761Z-27582-uydzl1`. This WebKit journey used programmatic DOM activation.

Managed native ACK passed the exact test in `20261229T190706372Z-37484-sthokj`, compiling past the lifetime and facade errors. The authoritative Hub descriptor build and shared editing gate remain open. [Production gates](ifc-production-gates.md)

System WebKit also downloaded a native 366 × 414 PNG. The independently decoded RGBA matched the actual canvas exactly and the download matched its Blob, SHA-256 `8445b3e20c832b6bab97e1c74487f99557f6db83257cbcbe2489f3cf9d984307` in `20261229T193746244Z-28521-hpp96p`. The PNG host was rebuilt through registered cc in `20261229T193739627Z-28381-2ecokq`. This was a programmatic activation.

System WebKit also performed the actual authorized IFC4 real edit in `20261229T194058191Z-33196-jfjjh6`. The native download matched the Firefox edited bytes and exact one-record change, SHA-256 `37fe0ecc38ac5465ba1f52e35f0bbe057c63e628c44ad304546ab2539245d77f`. Independent WebIFC confirmed #25317 has value 91 and exactly 24,791 unrelated records stayed unchanged in `20261229T194130048Z-33972-v1vox2`.
