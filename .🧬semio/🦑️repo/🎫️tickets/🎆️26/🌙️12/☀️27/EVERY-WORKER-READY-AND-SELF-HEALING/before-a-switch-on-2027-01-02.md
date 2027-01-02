# 🔌️ Before the sync of a switched-off Mac goes on again

Begun 2 January 2027, 07:44. Nobody switches on with today's program (tried by change-sets, 07:33: what was written there goes out first, over newer texts). This page collects what has to be settled per Mac before that day.

## For every one of the twelve
1. Version 80 is proven and lies there; the coordinating session gives the word for that one Mac.
2. A whole look, to the end, right before.
3. The list of what was written there over paths that others have changed since it last received; joined; the joined text lies in the file there.
4. The open files below are settled.

## Open files: written there, not secured, and live has another sending of the same path
Named by live-is-whole, 2 January, about 07:43.

| Mac | File | Why not secured | Settled when |
|---|---|---|---|
| g1-m01, g1-m15 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json` | 1.4 MiB, above the limit of today's gate there | its sum equals `3e4a8440c4e86863da93726bebc49f9779f857a92ab669eadba18985bcfeb297` (live) or another text in the store; otherwise secured |
| g1-m01 | `.🧬semio/🦑️repo/🚧️blockers/` `g1-m07.jsonl`, `g1-m10.jsonl`, `g1-m15.jsonl`, `g1-m16.jsonl`, `g1-m18.jsonl`, `g1-m21.jsonl` | above 1 MiB | the same; no hurry |
| g1-m01 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/picker-destination-token.json` (387 bytes) | its name looks like a key | **sum only,** never opened, copied or secured: equal to `57a2c14a71e1089c753eb2c971ef4f4a75771ca839daec3e51562485c08e7b6c` means nothing to do; different means it stays there and stands here |
| g1-m01 | `🌎️hub/Cargo.lock` (written there 2 January, 07:39:30) | 3.0 MB, above the limit; same size as live | the same |

**None of these can be answered today (measured 07:42):** the gate on both Macs is the old one. It refuses files above 1 MiB, and it gives a sum only together with the content (tried with `Cargo.toml`). A sum without content needs gate 42, and that does not reach a switched-off Mac before `adopt` or the order "renew only the gate". The third file was therefore not asked for at all.

## The full list, and the board entries nobody has
**745 files of twelve Macs** of this kind stand in the shared notes, `not-secured-and-on-live-2027-01-02.tsv` (live-is-whole, 2 January; from the sizes of my looks, no text opened). g1-m05 has no record. 600 ordinary ones have the same size as live and are probably the same text; the sums settle them together. 81 have another size; the rest are 34 journals and 26 locks. Four have a name like a key (g1-m01 one, g1-m08 two, g1-m21 one): sum only, never opened.

**On nine Macs their own board journal is longer there than on live,** so it holds entries the board never got. Secured nowhere, because each is above 1 MiB:

| Mac | Bytes there | On live |
|---|---|---|
| g1-m08 | 3,812,299 | 775,057 |
| g1-m20 | 4,624,398 | 3,224,054 |
| g1-m02 | 1,444,773 | 1,011,858 |
| g1-m06 | 1,079,109 | 753,095 |
| g1-m03, m11, m12, m17, m21 | smaller differences | |

**First use of gate 42 on each of them: its own board journal** (`read` in parts; additions only, so the longer one contains the shorter, to be proven by sum of the common beginning). With the old gate it cannot be read at all, on g1-m06 not even if its checkout comes free.

## The switch itself (agreed with change-sets, 2 January, 07:50 to 07:55)
- **Gate 44 goes onto a Mac before version 80 or together with it, never 80 alone.** The old gate switches on by deleting the file; 80 would take that for a lost switch and stay off. change-sets puts 44 into the copy for g1-m18.
- **From gate 44 and version 80 on,** every way of switching on writes `{"version":1,"enabled":true}`; the file is never removed. In the source, not compiled or tested yet at 07:55.
- **With version 80 a missing file means on only where the last known word was not off.** That word is published as `origins/<mac>/switch.json` (`version`, `on`, `sinceMs`); a lost switch is told in the daemon's own notices (`daemon.switch-lost`).
- **New to read per Mac:** `origins/<mac>/staying.json`, how many own texts stay unsent and why, without names. It belongs to the look before a switch-on.
- **Until a Mac has both,** a missing file there means ON, and `switch-guard.py` goes on watching it.
