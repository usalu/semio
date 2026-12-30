# 🧩️ Split plan of the norm plugins

Goal: split norm the way stdio is split: one clear subject per plugin, one authored owner roster, group tags, load and unload at runtime.

## Finding
- Five components existed. `norm` was a catch-all of four unrelated families, `norm-eurocode` was the heaviest (49 MB compressed).
- Compressed cores of 27 December: about 13 MB fixed plus about 9 MB per family. Fifteen single plugins would add up to about 335 MB instead of 192 MB, so families stay the unit, as in stdio.
- stdio keeps all identities `s.stdio.*` in a base plugin, and each family hosts the runtime and depends on that base. For norm that base would cost every visitor about 13 MB for definitions alone. Norm plugins stay independent instead: the plugin that ships a family owns its identity `s.<plugin>.<family>`.

## Plugins

| Plugin | Families | Tags |
|---|---|---|
| `norm-energy` | din18599, din4108, din16798 | norm, building-energy |
| `norm-product-data` | iso16757, vdi3805 | norm, product-data |
| `norm-eurocode` | en1990, en1991 | norm, eurocodes |
| `norm-eurocode-ground` | en1997, en1998 | norm, eurocodes |
| `norm-eurocode-structural` | en1992, en1993, en1994 | norm, eurocodes |
| `norm-eurocode-materials` | en1995, en1996, en1999 | norm, eurocodes |

The plugin `norm` is gone; `norm` is a tag. Identities of six families change (din4108, din16798, iso16757, vdi3805, en1997, en1998). There is no compatibility layer: documents of these six families written before are not opened by the new plugins.
