# Rewriting board runtime

The Rewriting dev entry registers Puzzle’s existing board session constructor for both `s.trinity.rewriting@1/*#editor` and `#viewer`. Its contribution declares the Puzzle browser session module and engine; the Vite config consumes the contribution, and the site engine inventory includes `puzzle`. The focused test validates a language-neutral JSON fixture with Ajv and resolves both factories through the real shell resolver (1 test, 5 assertions; run 20261231T160146851Z-71382-75tzdo). Repo typecheck was requested and remains pending. A site bundle and browser attachment still require the coordinated build.

Variant site metadata test updated for Puzzle engine and both variant tests passed (20261231T161050699Z-26511-fb19pw). Graph remains in site inventory: framework omission policy includes it unless an explicit scoped omission flag is enabled; no generic shell proof was established to remove it.
