# 🛡️ Proposal to the framework owners: fixture identities lend no Work (2026-12-24)

**Problem.** `fixture_identity()` installs a Work lender; the guest is handed an identity without one. Production code that authored through the handed identity passed every native law and failed only in the browser (FEM, 2026-12-10; Raster's Demo load, 2026-12-24).

**Patch** `fixture-identity-like-browser.patch` (l1; not compiled; **not for this build**): `fixture_identity()` lends nothing, `lending_identity()` is what a test asks for when it authors itself, `bare_identity()` goes away.

**Difference that remains.** The guest's identity is of the *forwarded* kind; a `'static` forwarded fixture cannot exist, because its allocation loan lives in a closure. So code that lends only when `needs_forwarded_work_lender()` is true (transaction commands, time travel, the exchange wrapper) is refused under the bare fixture although the browser succeeds. Such a red test is answered by admitting an own receipt (`with_turn_identity`), which works for both kinds, not by `lending_identity()`.

**Affected: upper bound.** A crate turns red only where a law lets production code author through the fixture, or authors itself without saying so. Calls of `fixture_identity()` per owner:

| Owner (test crates) | calls |
|---|---|
| framework 🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests | 253 |
| ✏️s/🧑‍💻dev | 149 |
| plugin 🏗️fem | 127 |
| plugin 🖍️draw | 113 |
| plugin 🖨️raster | 107 |
| plugin 📕️norm | 104 |
| plugin 🏭️process | 93 |
| plugin 🧩️puzzle | 82 |
| plugin 🌊️flow | 81 |
| plugin 📐️cad | 77 |
| plugin 🌀️procedural | 73 |
| plugin 📏️layout | 73 |
| plugin 💡️reasoning | 71 |
| plugin 🌍️gis | 61 |
| plugin ✒️writer | 48 |
| plugin 📸️remodel | 46 |
| plugin 🀄️wfc | 44 |
| plugin 🔋️energy | 42 |
| plugin 🗄️stdio | 40 |
| plugin 💠️lowpoly | 29 |
| plugin 📋️forms | 28 |
| plugin 🎞️animate | 27 |
| plugin 📖️playbook | 26 |
| plugin 🕸️dag | 25 |
| plugin 🧱️block | 24 |
| plugin 🏙️bim | 23 |
| plugin 🪵️sourcing | 20 |
| plugin 🗒️note | 20 |
| plugin 🪐️space | 19 |
| plugin 🔱️trinity | 18 |
| plugin 🎥️shooting | 18 |
| plugin 🌿️vcs | 17 |
| plugin 🏛️architect | 17 |
| plugin 🎬️sequence | 16 |
| plugin ➗️mathematical | 16 |
| plugin 📜️imperative | 13 |
| framework 🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor | 13 |
| framework 🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction | 3 |
| plugin 🎪️demonstrator | 2 |
| framework 🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs | 1 |
| framework 🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing | 1 |
| framework 🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration | 1 |
