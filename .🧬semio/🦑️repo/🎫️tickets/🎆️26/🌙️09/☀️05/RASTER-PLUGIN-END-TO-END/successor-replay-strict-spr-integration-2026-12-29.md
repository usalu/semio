# Strict SPR verifier integration — 2026-12-29

The retained history source frame owner now calls finish_complete for its paid source range. Its exact range-length check remains in place. A missing commit or uncommitted suffix maps to the prior exact-committed-span diagnostic; other finish failures keep the prior incomplete-verification diagnostic. Recovery readers were not changed. The existing source-frame test covers valid nonzero-offset ranges and rejection of header-only and truncated ranges; the verifier's neutral complete-stream law also covers a complete uncommitted frame.

No build or test ran as directed. The changed native source remains unverified by compilation. This integration verifies complete SPR framing and commits, not semantic mutation membership or an archive ownership receipt.
