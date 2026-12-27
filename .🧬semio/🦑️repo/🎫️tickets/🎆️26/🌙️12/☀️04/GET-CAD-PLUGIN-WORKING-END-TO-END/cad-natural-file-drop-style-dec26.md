# Natural file-drop stylesheet recovery

Recovered the authored 84-byte `🏛️ShellHost/🛬️natural-file-drop/🎨️.css` from the authorized mesh read on `g1-m02` (`20261226T174324354Z-60160-8v8wk2`). The live and pinned renderer trees lacked the imported file, and `g1-m14` still reported it missing at the same check. The live copy was created exclusively and verified against the source bytes. Its SHA-256 is `65fa3f7931da2a3a02703c0829314bd00fc88f326a2eefeb22f0cdf3568f5915`.

The existing shell handler marks either the owning window or a bare canvas with `data-file-drop-target`. The recovered stylesheet draws a two-pixel inward outline in the system `Highlight` colour. It adds no overlay node or hit target and introduces no visible strings, so file routing, foreground state and localized picker notices continue through the existing shell path. The stylesheet leaves unmarked surfaces untouched.

The focused renderer test run passed all 19 existing cases in two suites with CSS imports enabled (`20261226T174454345Z-65727-znv7b3`). Those cases cover moving and clearing the target marker, window selection, accepted and foreign drags, ordered open and per-window import routing. A separate jsdom computed-style check verified that attaching and removing the marker applies and clears the inward outline on both a window and a bare canvas (`20261226T174507166Z-66125-sz3uhz`).

```sh
SEMIO_LANGUAGE=en repo tools exec --light node -- node_modules/vitest/vitest.mjs run \
  --config "<ticket>/cad-natural-file-drop-vitest.config.ts"
```

The stylesheet is the only product file changed. No browser, Vite bundle, or Pages write was started for this recovery.
