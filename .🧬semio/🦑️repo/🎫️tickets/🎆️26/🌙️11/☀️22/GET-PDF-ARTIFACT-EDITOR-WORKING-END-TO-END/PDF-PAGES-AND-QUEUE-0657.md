# PDF Pages and release status around 06:57 UTC

The deployed HTTPS entry point and PDF plugin descriptor each returned HTTP 200 and matched the two installed Pages files byte-for-byte (`20261228T065443667Z-10389-f4vtdh`). This confirms those two deployment assets remain served. Actual edit and Save proof comes from the earlier deployed browser runs in the ticket.

At 07:14 UTC, a second read-only check independently matched all 241 installed files against the checkout's existing deployment manifest, totaling 120,546,937 bytes (`20261228T071450336Z-5865-37g7i3`). The latest local entry and fallback match, the hostname is correct, and the longest installed path is 149 characters. This verifies consistency with the installed manifest, not a new seal or build.

The fresh release still has only its pre-build owner snapshot (`20261228T065646688Z-35503-7ys7px`). The current source owner-graph check passed with the stdio to stdio-pdf closure and stable IDs (`20261228T065140977Z-72835-5rso05`). The exact Rel43 parent request and native PDF controls check had no compile or static seal yet. Completed release evidence remains independent of the deployed milestone.

The mounted observation-only fleet schema fix lets the signed TypeScript source reader parse the previously rejected live refusal count. Running native repo embeds the previous schema. Separate read-only doctor runs still refused the g1-server checkout and g1-m14 registration, so the pending release uses the local queue. See [Fleet contract diagnosis](FLEET-REFUSAL-CONTRACT-0640.md) and [Rel43 queue setup](PDF-RELEASE-QUEUE-0641.md).

At 07:43 UTC the deployed HTTPS entry returned HTTP 200 and matched the local installed index byte-for-byte (`20261228T074308947Z-66054-jsl8t6`). The deployed PDF plugin descriptor also returned HTTP 200 and matched the installed 234445-byte file (`20261228T074331694Z-68244-nyuh5k`). No Pages files or deployment actions changed.
