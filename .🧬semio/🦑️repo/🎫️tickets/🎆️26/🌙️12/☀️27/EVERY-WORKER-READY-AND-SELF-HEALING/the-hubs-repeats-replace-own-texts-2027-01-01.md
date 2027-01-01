# 🔁️ The hub's repeats replace authors' unsent files (1 January 2027)

**Chain, seen at 07:02 today:** the healer on the hub compares the manifests (`Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json`) of the Macs with the fleet's head (`🚑️healer/🧹️disk-sweep`, every five minutes). Where a Mac holds other bytes it asks the hub to send the head again. The repeat has the old text and a new clock, goes to every Mac, and there it replaces an own unsent edit whole.

- 07:02:07 45 requests for g1-m05 and g1-m12 (`v1/fleet/heal/audit/g1-server-held.jsonl`)
- 07:02:16 the hub sends them, sums unchanged
- 07:02:20 g1-m17 loses two edits of the layout author: `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml` (own d66d64869ece, repeat 38e01b84060b, unchanged on live since 24 December) and the `Cargo.toml` of its `📤️export` (own d6eb3792272f, repeat 3be491219aab)
- 06:57:17 to 06:57:29, the wave before, g1-m20: four edits of the wfc author, each replaced by a repeat: `🔲️grid2d/Cargo.toml` (00428a531247, three own members), `🧊️3d/Cargo.toml` (690d29c81b94, three), `🧱️grid3d/Cargo.toml` (ed67c351c38a, four lines) and the schema's `Cargo.toml` below `◻️2d` (9944c6c46e3c, six). None of these lines is on live. Secured in `set-aside-secured/g1-m20`.

**How much, 27 to 31 December** (from the list of 31 December; today is not in it): the hub repeated 11,122 times, 1,206 paths, counted until today. 468 texts that no journal knows were replaced by such a repeat, 237 paths:

| Mac | | Mac | | Mac | |
|---|---|---|---|---|---|
| g1-m08 | 138 | g1-m06 | 32 | g1-m07 | 6 |
| g1-m01 | 96 | g1-m15 | 13 | g1-m03 | 4 |
| g1-m11 | 65 | g1-m18 | 11 | g1-m10 | 4 |
| g1-m17 | 43 | g1-m22 | 9 | g1-m16 | 2 |
| g1-m20 | 37 | g1-m21 | 8 | | |

401 of the 468 are secured; the other 67 were not readable (most are locks above 1 MiB, not checked one by one). On the five Macs sorted so far (m02, m08, m20, m21, m22) six of them, all on g1-m20, have lines that stand nowhere else. Many may only be older versions; the rest is sorted tonight.

**Stop:** no switch, and the healers' pause does not hold it. Proposal: `"origins": []` in the schema of `disk-sweep`.

**Cure in the sync:** an arriving event whose sum is this Mac's own base brings nothing new and must not replace an own edit (sent to change-sets with the case as a test).

## 07:31: today, counted with `repeat-victims.py`
- Since midnight the hub repeated 730 times, 464 paths.
- **The eight sending Macs: no own text was set aside by one.** Likely why (not shown): they send an edit soon after it is made, so a repeat seldom meets an unsent one.
- The four switched off at 07:05: seven own texts, three on g1-m17 (06:56:37, twice 07:02:20), four on g1-m20 (06:57); g1-m06 and g1-m03 none. All secured.
- **Six of the seven are whole again:** every line of them stands in that Mac's file of now. Still missing: six lines in the schema's `Cargo.toml` below `🀄️wfc/🗿️artifacts/◻️2d` on g1-m20 (9944c6c46e3c).
- The counter runs on and rings at the next case.
