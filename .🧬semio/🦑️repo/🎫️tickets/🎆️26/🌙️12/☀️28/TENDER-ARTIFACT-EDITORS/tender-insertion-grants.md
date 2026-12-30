# Separate Work and Copy grants for Tender insertion

The native replacement copier previously charged UTF-8 boundary reads and copied bytes through the same callback. With two four-byte scalars and an exact four-byte Copy grant, the boundary read consumed one byte of that grant and the cursor never advanced. The regression failed against the original implementation in `20261229T184757709Z-81561-5wo36e`.

The cursor now charges source inspection as Work and staged bytes as Copy. It retains the pending boundary and its authorization across both types of refusal. It can finish a multi-byte probe with one Work per turn and reuse the proven boundary when Copy arrives later. The same insertion buffer is retained and its actual written extent matches the Copy charge. The existing native mutation constructor continues to use this cursor.

All 12 tests in the focused real-source Rust lane passed in `20261229T184902477Z-84449-m0o46f`. The two shared grant cases independently passed the Node UTF-8 decoder in `20261229T184916471Z-85063-6fit5o`. This verifies the replacement stage, ahead of the unmounted editable PDF file action.
