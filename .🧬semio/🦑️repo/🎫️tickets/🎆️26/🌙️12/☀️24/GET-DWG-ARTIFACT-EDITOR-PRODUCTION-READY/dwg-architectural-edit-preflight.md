# Architectural edit proof and preview preflight

No definite separate next blocker was established by this static inspection. The strict sequence in verify-dwg-fixtures.mjs:40–49 runs the architectural browser case and only later invokes the independent acadrust oracle. The browser test ✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧪️tests/🌐️native-browser/🟦️.test.ts:74–82,116–167 opens the actual AC1024 architectural asset, uses the accessible Line button, clicks fractional surface positions (0.51, 0.41) and (0.76, 0.59) at 1800×1100, escapes, saves and reopens. Screen-relative inputs do not assert absolute world coordinates; image difference alone does not establish a line.

The later independently parsed oracle in ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export/🧪️tests/🔮️acadrust-oracle/🦀️.rs:453–505 compares architectural source with architectural-edited.dwg, checks the expected input entity count, preservation of existing geometry/layer/color and existing line endpoints, exactly one added entity of actual acadrust Line type, and nonzero line length. This proves a line was added, but does not measure mapping of clicked pixel positions to its world endpoints. A neutral stronger test would independently project the two chosen screen points through the measured viewport transform and compare the decoded added endpoints within a stated tolerance; run it against a real packed browser asset. Existing static evidence does not establish whether overlay placement, fitting, snapping or drawing extents invalidate the current points.

For a retained static preview or successfully staged Pages checkout, the existing owner command is:

`repo './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts' static-site serve '<retained-preview-directory>' 0`

The final 0 requests an available port. The prior ticket handoff documents this owner serving a fixture and the staged Pages directory; the finite launcher's private packed candidate is removed after proof, so it is only usable while it still exists unless a separately retained verified asset is available. No server was launched.
