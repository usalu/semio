# World rest-pose notice recovery

The World3d host conditionally renders a localized notice when `scene.rigJson` is present and imports its formatter from the absent rest-pose owner. The existing localized-label helper is live. Fleet g1-m17 supplied the genuine 481-byte owner, SHA-256 `074bfd11cb75938e1fc7da42342e423f69de8c1f42bdb34ad2f0da8038673f78`; the verified peer bytes were exclusively created (`20261227T054632235Z-4520-5h3xkm`).

The language-neutral `rest-pose-cases.json` and focused `rest-pose-check.test.ts` check missing versus present rig data, English, German regional locale, and the established multilingual behavior for an unsupported language. AJV validates the fixture and an independent SQLite expression produces the same expected output. One test and nine assertions passed (`20261227T054710594Z-5926-91pjqu`). Integrated browser/build verification remains pending.
