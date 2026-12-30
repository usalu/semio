# Vite bundle minification fallback

`site/release/minify.ts` invokes the installed esbuild transform interface with ES2022, ESM for JavaScript, and inline legal comments. It transforms one emitted `assets/entry-*.js`, `assets/chunk-*.js`, or `assets/{entry,chunk,asset}-*.css` file at a time; it does not traverse or modify plugin modules, raw `asset-*.mjs`, HTML, maps, Wasm, or other assets. Names and relative references are retained. The helper rejects source-map references rather than publishing stale maps and detects ordinary source changes during each transform.

After an unminified Vite build and before packing, from the live checkout run:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- '<ticket>/site/release/minify.ts' '<distribution>' '<ticket>/🗑️generated'
```

The scratch directory must exist and share the distribution's filesystem; replacement uses rename and a cross-filesystem error stops the run. Use a disposable distribution with no concurrent writers. Cancellation is observed between files and after the current esbuild transform; files already replaced remain changed on cancellation or error. Per-file input and output are held in memory, and the esbuild service may retain memory between transforms. The largest-file peak, total build memory and elapsed time on the real distribution are unmeasured; the helper does not make Vite's own graph/emission stage smaller.

The language-neutral fixture passed two tests and nine assertions (20261228T020301863Z-37444-mchkt0). Independent `es-module-lexer` and `css-tree` parse the resulting dynamic import and CSS URL, and a real dynamic import resolves the minified second module. A mapped source is rejected without replacing its file. No site build or browser run was performed.

Content changes while Vite's original hash-bearing filenames remain fixed. A deployment that has already served those names with immutable caching can retain stale bytes. Also, the `version` expression in the inspected `site/pack.ts` hashes the split-Wasm records, entry names and source URL; this audit did not establish that it covers the final JavaScript and CSS bytes. Verify the separate final-byte receipt/version and deployment cache behavior before using this fallback for publication.
