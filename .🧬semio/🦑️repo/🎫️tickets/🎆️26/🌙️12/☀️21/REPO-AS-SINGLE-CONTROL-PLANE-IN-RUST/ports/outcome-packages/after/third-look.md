# 🩹️ third-look: repairs after first-look

`third-look.patch`, 7 files, on the live state of 2026-12-23 18:39. No Rust. Independent of `second-look.patch`: no shared file, either order.

- 🛡️ **Warden sources:** the list of files behind the code digest now names `🗣️language/🔢️quantity/🟦️.ts`, which the warden imports since first-look. Without it a running warden keeps old code when that file changes.
- 🛂️ **Classes test:** expects "1 younger grant" / "1 jüngere Zusage (new) wird angehalten" and checks the plural in both languages.
- 🍃️ **Two leaves:** `🏗️native-build/📖️texts/🚨️refusal/🟦️.ts` holds the refusals without the progress import. `ceiling-leaf` loads 43,377 bytes (budget 80,000 → 46,000), `learned-peaks-leaf` 72,873 (110,000 → 76,000). The exception of the size law now names this smaller file. No file in either leaf was changed by first-look.

Checked: 134 test files next to the change; both repaired files are green. Ten files are red, with the same failing cases when live's versions of the 7 files are put in. Outcome law unchanged (1973 sentences, 468 cases, 66 findings).

Still red in the size law on the live state of 18:50, not from here: `capacity-entry`, 1,010,561 of 773,000 bytes and 77 of 63 modules; it reaches `🧭️routing/📥️invocation`. Red before first-look too. `refusal` and `unknown-command` were over their budget at 18:39 and are within it again.
