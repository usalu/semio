# Natural File Path Boundary

The live XLSX save refusal came from the launcher data directory: its length 137 plus the local document folder, digest, and staging suffix length 134 gives 271, exceeding the existing 256-character path limit. The shorter in-ticket data directory gives exactly 256. Production admission correctly refused the long path; no production change was made.

Added language-neutral boundary data and a targeted Unix/Windows test: the 256-character staging path is admitted and the 257-character path is refused. `repo tools exec --light bun -- test ... -t 'admits the exact storage path limit'` passed (run `20261220T085754437Z-51277-8ic2f2`). A broader Bun invocation also passed this test and the existing refusal test but failed an existing archive comparison because the decoder returns `Uint8Array` while the fixture contains arrays (run `20261220T085749759Z-51027-gbdcuf`).
