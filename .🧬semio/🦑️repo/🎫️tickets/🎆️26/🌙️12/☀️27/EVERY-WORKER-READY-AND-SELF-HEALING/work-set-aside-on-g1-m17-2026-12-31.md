# 🧩️ Why g1-m17 cannot take new tools: half of its author's work was set aside (31 December, 22:55)

- g1-m17's `🛰️backbone/🧱️worker-wire/🟦️.ts` (unsent) imports `parseBrowserActorSaveOriginalOutputV1`. No version ever sent has that name.
- The author's own `🎯️action-handoff` had it. When g1-m16's version of 22:04:06 arrived, the sync put the author's unsent texts aside and laid g1-m16's over them.

| Set aside | File below `🌐️browser-bundle/🎯️action-handoff` | Sum | Lines only in the author's text / only on live |
|---|---|---|---|
| 22:04:08 | `🟦️.ts` | b6cc15d2b5c8 | 58 / 12 |
| 22:05:05 | `📮️requests/🟦️.ts` | 2d89961285f8 | 70 / 2 |
| 22:05:47 | `🧬️schema/🔣️.json` (below `🔌️plugin`) | 8a0dd2a97c9a | 324 / 108 |
| 09:37 | `original-media.ts` | 8dfead7eedcd | not compared |
| 09:37 | the TypeScript package's `action-handoff/🟦️.ts` | 11c65a478862 | not compared |

All five and `worker-wire` (ba24859dfe9a) lie in `~/.local/share/semio/own-texts-secured/g1-m17/<sum>`.

**Cure:** both sides joined by the author or whoever merges for them. Taking the import out would hide the work, not save it.

## 23:20

- change-sets tried it in a closed copy: one file on live is enough (`🎯️action-handoff/🟦️.ts` with one function and its type more). `worker-wire` need not go to live.
- A second gap of the same kind: the author's `🎭️actor/🖼️wire-turn/🟦️.ts` imports `wireExactNaturalV1`, set aside at 09:38:37 with `🔖️turn-result/🟦️.ts` (2e247d510133, secured). The tools do not load it (looked up in 16 sealed file lists of the hub).
- 145 texts were set aside there today; all secured except two `Cargo.lock`.
- g1-m17 serves with its last good tools, so it is not idle.

## 1 January, 00:40

One file is NOT enough (change-sets, 23:22): the tools also miss `buildViteArtifactWithInventoryV1` of `⚡️caching/🌐️vite/🟦️.ts`; the author's own playground file asks for it. One stage brings both on 1 January.

## To build (stage of its own, after `a-taking-over-says-it-got-no-memory`)

A promotion that fails because installed packages are missing (g1-m18: at least 15 vain tries) says so in plain words and rests until the stage `dependencies` is through.
