# UTF-8 filenames in multipage Layout exports

Each page file in an SVG or PNG ZIP now keeps the document title’s Unicode letters, marks and symbols. The writer copies whole UTF-8 scalars into a 64-byte stem, then writes the existing page number and extension within its 80-byte buffer. The filename replaces path separators, whitespace, controls and bidirectional controls with hyphens. It also avoids hidden leading dots and reserved Windows device stems. The scan remains bounded per page.

The page ZIP interface takes a UTF-8 string and writes bit 11 in both local and central ZIP headers whenever the name contains non-ASCII bytes. The data descriptor retains bit 3. Fixed package and asset members continue to use ASCII and their existing flags.

The options fixture covers nine names, including accents, a decomposed name, CJK, emoji, a path-like input, two reserved Windows stems, and truncation immediately before an incomplete character. The application page archive test exports selected pages as both SVG and PNG, checks matching local and central names and flags, and leaves each localized archive available under the ordinary `SEMIO_EXPORT_PAGES` fixture hook.

The lightweight Rust witness recompiles the actual production naming and ZIP header functions without rebuilding the guest. The previous implementation failed its expected names in `20261227T113027962Z-31938-1p0f6o`. Python’s ZIP reader matched an independently written streaming archive, including both flags and the three fixed package names, in `20261227T113205488Z-36109-if9efc`. Third-party fflate read the same generated archive in `20261227T113220192Z-36795-tlwr8x`. The pinned Rust compiler parsed the four changed Rust sources in `20261227T113220180Z-36794-87j0u5`.

The application integration test awaits the next live native verification cycle. The frozen POC source cut is separate.
