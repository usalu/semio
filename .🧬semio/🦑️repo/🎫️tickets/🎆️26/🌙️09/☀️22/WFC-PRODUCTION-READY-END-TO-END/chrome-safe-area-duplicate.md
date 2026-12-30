# Chrome safe-area duplicate declarations

Removed duplicated leading-reserve declarations from `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🛟️chrome-safe-area/🟦️.tsx`. The retained per-shell implementation uses the established namespaced transient keys, accepts the optional root used by the scope resolver, and rejects negative published widths. The two leading-clear style bodies were identical; retained the more descriptive version. Trailing-reserve logic and callers were preserved.

The previous React host test hit duplicate-symbol transform errors in run `20261227T054801630Z-99691-3c0q14`. The standalone Bun TSX transform now passes and includes both public exports, run `20261227T054912831Z-1741-yh2hxs`. The other owner is rerunning actual host tests; transform success does not by itself establish runtime behavior.
