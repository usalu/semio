# Bounded PDF panel label composition

27 December 2026, 12:47 UTC.

Bookmark, layer and attachment labels now pass their display fragments straight to a fixed-size UiText buffer. The shared helper counts fragment lengths safely, copies through the last valid UTF-8 boundary and uses the existing clipping marker. It does not allocate a concatenated copy of a potentially large imported title or name. Existing standalone UiText clipping shares that implementation for its over-budget case. Exact values and action arguments continue to use normal admission.

Six neutral vectors cover empty, exact limit, adjacent parts, two-, three- and four-byte boundaries and a 60,000-byte imported fragment. The Node byte model, prior concatenate-then-clip result and independent iconv-lite codec agree. The mounted source control passed after failing before the change. Pinned Rust parsed the shared owner, unit test and PDF caller. The exact method and mounted native regression type-checked without code generation. The full crate and browser were not run.

## 13:06 UTC

The accessible text layer also uses the bounded helper for document title, document language and object text labels. The row stays byte-for-byte equivalent after clipping while avoiding full-string copies of imported metadata and long page text runs. The added source control failed before the change and passed after it; all eight focused label checks passed, and pinned Rust parsed the mounted text-layer source.
