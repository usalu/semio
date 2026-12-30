# Staged browser attachment boot failure

Prototype `q` reached ShellHost and crashed while reading `documentId`. Its staged ShellHost assumed `browserDocumentAttachmentV1` returned an optional folder, but the staged and live helper returns a discriminated result: `none`, `ambiguous`, `elsewhere`, or `folder`. Fresh boot returns `none`, which has no `entry`. The current live ShellHost narrows the result before reading the entry.

The following live TypeScript owners were relayed to stage to keep the current ShellHost and its imports coherent. Paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`:

- `🏛️ShellHost/🟦️.tsx` (`e2020ccf32927ce134942551accfd92600472d340611788f5663413d7afc01d0`)
- `🏛️ShellHost/🗂️local-documents/🟦️.ts` (`be1e214dc08589feeb35f65b061cd1abf243b63b7f9bb96bce8947b3b8fe7c16`)
- `🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.tsx` (`6470bc25e915803bd87aa8f6e29e60002f492e8f66280c6f7f12e1b8347fd400`)
- `🏛️ShellHost/🗂️local-documents/🚧️library-mode/🟦️.ts` (`7380e39f4340adeda8f3ce091dd80596a54e44cac89eebfa664b4e153626b59a`)
- `🏛️ShellHost/🛟️browser-recovery/📚️library/🟦️.ts` (`beddd7ec84bd80abb5d204c63a05f505cac0a867c8c16677ce3c6bfff1733e5d`)
- `🏛️ShellHost/🪪️shown-document/🟦️.tsx` (`16fc88c9f4c97608eea0948b1b0aac3fd35182be21e122d5494747f54a12c76d`)

The staged static linkage check found zero problems in 2,458 modules. The existing staged attachment fixture test passed 15 assertions, including an independent SQLite oracle. These checks do not prove packaged browser startup; a new packaged Chromium run is required. No package build or guest mutation was performed.
