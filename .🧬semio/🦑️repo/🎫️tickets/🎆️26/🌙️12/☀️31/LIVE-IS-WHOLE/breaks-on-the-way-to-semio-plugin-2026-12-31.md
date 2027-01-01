# Breaks on live on the way to semio-plugin, 31 December 2026

What each compile of `semio-plugin` (or of a crate below it) met first, why, and for how long live was broken. "From" is the arrival of the text that broke it, "to" the arrival of the text that mended it, both from the journals; a duration is only as good as these two. A break hides the ones behind it, so later breaks may have existed earlier.

| # | Broken crate(s) | From | To | Minutes | Cause | Found by |
|---|---|---|---|---|---|---|
| 1 | semio-framework-kernel | 19:02:33 | 19:50:55 | 48 | g1-m16's change arrived in part; mended by g1-m07 | compile; mend proven 20:05:07 |
| 2 | semio-framework-pack-json | 20:04:29 | 21:14:28 | 70 | g1-m15's split: the root names files that had not been sent; g1-m18 took the lines out | whole-22, red 20:35; live green 21:25 |
| 3 | semio-os-store-backbone (`parse_canonical_token`) | not measured | 21:00:57 | | g1-m16's change arrived in two halves | compile at 21:00 red; compiled 21:42 (whole-29) |
| 4 | semio-framework-replication-causal | 21:00:58 | 21:27:54 | 27 | g1-m16 moved types to a new crate, their conversions stayed behind (E0117); mended by g1-m07 | whole-28, red 21:32 (live of 21:20); compiled in whole-29 |
| 5a | semio-framework-kernel-json, semio-framework-kernel | 21:32:43 | 22:05:11 | 32 | g1-m16 sent the wire type `OriginalMediaWirePreview`; the three files that name and carry it, written there at 21:31:04, came at 22:05:06 to 22:05:11, by themselves; why so late is not known | whole-29, red 21:42; compiled with these texts in whole-32, 22:06 |
| 5b | semio-plugin-decl-media-ingress | 21:33:57 | 23:27:56 (by g1-m10) | 114 | same change: the list of names in 🧰️framework/📦️packages/🦀️rust/🦀️.rs lacks the type; at 22:09 g1-m16's text of it equalled live, so the line is not written yet | whole-32, red 22:06 |
| 6 | semio-os-history | 21:53:04 | 22:34:51 | 42 | g1-m15's 🗜️deflate/🦀️.rs named 🪪️identity (from 21:53:04, whole-31-norm red at it; g1-m16 sent one at 22:07:48) and names ✏️edit-prefix/🦀️.rs, which was only on that Mac (b4b5e68b); landed by change-sets with four more files | whole-32, red 22:06; whole-31-norm |
| 7 | the plugin's reactor (📄️document/🦀️.rs, lines 369 and 435) | 21:58:41 | 1 January, 02:46:24 (g1-m03's text, landed by the coordinating session) | 288 | g1-m18 sent its own text of 🔗️backbone/🦀️.rs over g1-m16's; `queues_empty` went with it | by reading (change-sets; search over live 22:07); no compile has reached it |
| 8 | semio-plugin-decl-app | 21:30:32 | 23:38:49 (by g1-m10) | 128 | g1-m18 gave a function of the artifact-app trait the error type `OriginalTurnFailure`; `record` in 👁️view/🪪️operation-contexts, which it calls, still returns `Fault` (E0308, one error) | whole-35, red 22:21 |

**What they have in common (read, not measured for each):** 1, 2, 3 and 5 are changes of several files of which only a part was on live; 4 is a change whose own files did not fit one another. 7 is of another kind: two Macs hold different texts of one file, and the later sending replaced the other. The same Mac's name stands for 1, 3, 4 and 5; that says where the framework was worked on, not that anything was done wrong there.

**Our own time:** whole-30 (21:57) was red because our stage for 5 lacked the third file, not because of a new break on live.

**whole-35 (22:21, a trial, not live):** with the texts for 5b, 6 and 7 laid over live of 22:14, semio-plugin-decl-media-ingress, semio-os-history, semio-os-history-record-decode and semio-os-store-backbone were all built. So these texts close the three; only 8 stopped the run. What lies behind 8, semio-plugin itself among it, has not been reached. For 5b the line was mine, for checking only.

**Beside the way, tests only:** the unit tests of semio-os-history do not compile since 22:05:33 (g1-m16's 📚️frames/🧪️tests/🦀️.rs, two errors E0599; whole-37-history, 22:32).

**From 22:35 on** the run rests until morning (coordinating session). whole-38-plugin-folder is laid but not sent: the three texts, the missing name and one line for 8, the last two mine and for checking only. Lay it anew before use.

## When live did not even load (31 December)

| What | From | To | Minutes | Cause |
|---|---|---|---|---|
| hub | 17:12:39 | 17:59:39 | 47 | see brought-by-hand-2026-12-31.md |
| hub | 18:41:58 | 20:11:34 | 90 | the same |
| hub | 20:12:14 | 20:19:51 | 8 | the same |
| hub | 20:37:20 | 20:47:27 | 10 | the same |
| hub | 21:08:24 | 21:14:30 | 6 | old list, sent by g1-m07 |
| root | 21:05:18 | 21:13:50 | 9 | root's list named paid-window, whose manifest had not been sent |
| root, framework, hub | about 22:51 (root 22:52:39) | 23:01:39 | 10 | g1-m15's change named three new manifests that were only there |
| hub | 23:16:25 | 23:27:49 | 11 | old list, sent by g1-m15; 17 of 18 Macs still have the four old folders the tool lists |

g1-m15's completed change compiles: pack-json, its core, paid-window's crate, history's 🗜️deflate and semio-os-history, libraries, 23:22 and 23:34 (whole-40, g1-m07).

**1 January, 02:43:57:** semio-plugin compiles over live with g1-m03's text of the backbone (whole-46). Nothing lay behind break 7.
