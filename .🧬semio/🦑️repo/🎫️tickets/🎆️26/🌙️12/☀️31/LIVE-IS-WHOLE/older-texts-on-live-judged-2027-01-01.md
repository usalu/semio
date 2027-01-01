# Files where live holds an older text that went over somebody else's newer one (1 January, 05:30)

The list is fast-landings' (older-over-newer-2027-01-01.md, 27 December to 1 January, 05:25); change-sets has the cause. Compared here: the two texts, line by line, and for the doubtful ones whether live still uses what is missing. Read, nothing run. **30 different files, none of them explains a red crate but the first.**

| File | What live lacks | Judgement |
|---|---|---|
| store sync-folder, Cargo.toml (g1-m16) | the codec-registry dependency | LOST; mended without it, `folder-sync-without-a-lock-stage`, entry g1-server-4212 |
| ProgramBridge 🔀️extension-invoke, test (g1-m11's a2a1ec6e) | one test, `stale_invoke_answer_returns_the_exact_fault…` | probably lost; by day look whether `guard_extension_answer` still stands, then ask g1-m11 |
| reactor 🎞️command/📥️custody/🛂️manifest, tests (g1-m10's 09b60978) | 76 lines, `original_archive_producer_closes_before_media_source` | open; may belong to g1-m02's unsent media work. Ask g1-m10 |
| 🎒️pack/🔤️json 📄️string-token (g1-m04's ba0dade6) | the test module, 46 lines | open; g1-m18 took it out while splitting pack-json. Ask g1-m18 whether the tests stand elsewhere |
| trinity rewriting, 🦀️.rs (g1-m21's ecf3185c) | `pub mod rewrite_lhs` | NOT to be put back alone: the generated file it names is not on live |
| iso16757 📤️ifc-source (g1-m07's 5821fd15; from the norm landing, not in the list) | 25 lines, release in steps | open; ask g1-m07 and g1-m08 |
| plugin testing 👷️work (g1-m04's 62bf63f8) | `close_original_source_effect_step` instead of `close_original_effect_step` | open; one word, look which of the two live has |
| ui 🧰️kit (g1-m22's 0719f055) | two modules, glyph and fit cursor | not lost: folders and every use are gone from live as well |
| store owned-schema, two files (g1-m07) | a constant for archive members | not lost: it stands in the archive schema now and is used from there |
| ui contract package.json (g1-m15) | five colour exports | not lost: live has all six |
| hub stdio 🎵️media, 🔤️text (g1-m07) | the older way of declaring codecs | not lost: live has a newer form; the component compiled green at 03:16 |
| hub stdio Cargo.toml; ⚖️fleet; 🧱️scene; two package.json | live has the same or more | fine |
| kernel 📚️plugin-catalog 🟦️.ts (g1-m10) | one optional field, `guests?` | not lost: live has it, line 47 |
| 🖼️assets/README.md | lines of text | not looked at closer |
| 🗂️schema-document-index, 12 files | one or two lines each | generated; to be made anew, not put back |

**Open for the day: 6.** None is put back without its author or a look at who took it out.
