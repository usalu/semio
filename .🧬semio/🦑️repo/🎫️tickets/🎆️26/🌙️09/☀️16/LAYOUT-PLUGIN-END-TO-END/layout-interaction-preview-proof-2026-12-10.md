# Layout preview, gesture cancellation, and verification

The previous goal turn made progress. The current goal remains active.

The Blueprint live preview is connected in current source. Drawing supplies fixed-size shape coordinates, and Layout projects them into the same page space as the document rendering. The preview is fenced by the initiating window, selected tool, parent, child, revisions, and exact page-reference identity. It leaves the document snapshot untouched. Ordinary Blueprint rendering skips preview work when a Drawing shape tool is inactive. The renderer's member lookup is being changed to reuse the already-qualified render source rather than probe the whole child table on each gesture. [Preview implementation](page-drawing-preview-implementation.md)

The retained dispatcher and early cancellation now yield when the original instance owner is busy. A valid Blueprint page switch cancels only the initiating window's active Drawing gesture before changing the page. Shape input on a page without a Drawing is quiet, and malformed or stale releases cannot keep the matching gesture active merely because the owner is borrowed. These changes do not create a child on a blank page.

The mounted Page Drawing browser gate now checks passive input on a page without a child, visible preview while holding the pointer, a single durable shape after release, parent Undo and Redo, and the same geometry after export and reopen. SVG comparison parses visible geometry in Chromium, ignoring representation details such as reordered attributes and definitions. The revised mounted browser script parsed in `20261210T193645426Z-67384-puga5z`, but has not run against Layout.

## Executed evidence

- The isolated native Rust harness executed the actual projection, release, shape tool routing and window cancellation methods. Nineteen neutral cases and the singular guard passed in `20261210T193819948Z-68978-u2jr53`. SQLite independently matched the five exact window cancellation cases in `20261210T193951341Z-70749-15ooh1`.
- Headless Chromium executed the real SVG comparator on the neutral fixture and rejected malformed XML. The independent sharp raster agreed on the added shape and reopened pixels in `20261210T193222698Z-62297-taxeey`. The [comparator test](browser-drawing-geometry.test.mjs) uses fixture SVG, not an exported mounted Layout document.
- Pinned rustfmt parsed the current retained dispatch, page work and Drawing owner sources and the Layout hosted body in `20261210T193906636Z-69872-xrqyoe`. This was syntax validation, not a full Rust compile.
- The owned TypeScript check `20261210T183637766Z-68946-4l9gv7` remained unadmitted on an older immutable source capture for over an hour. It was cancelled in `20261210T194004128Z-71006-w8v7y0`. Current native compilation and browser integration need fresh source. The observed four-gigabyte free-space range remains below the governed publication floor.

## Package path

The exact-source signed React picker, paint, upload and original Package read acceptance driver is prepared. It rejects the superseded source roster, and there is no owned current React and Hub publication to exercise. [Signed acceptance](signed-original-exact-acceptance-2026-12-10.md)

The hosted Layout actor now accepts a source-bound replay recipient, drives the paid hydration transfer and retires its recipient under the caller's ownership. A concrete recipient using the retained replay initializer and the mounted semantic link result are still needed. [Hosted replay frontier](layout-original-replay-owner-frontier.md)
