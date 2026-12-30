# Find-and-replace offset boundary

The live page-editor replacement helper took an optional folded offset from the native action. The prior loop evaluated the requested offset plus the query length before checking the folded text boundary. A maximum-width offset could overflow under the component’s enabled overflow checks. The browser/action payload can reach a saturated native offset via the number conversion. The replacement helper is also a public page-editor boundary.

The new loop first derives the last valid start using checked subtraction. It checks the start against that boundary before adding the needle length or slicing. The ordinary original-character mapping remains in place. Case-insensitive mapping now expands each Unicode scalar directly without allocating a temporary vector per scalar. Empty queries return before the source is folded.

Four neutral cases were added to the existing native content-operations fixture before the product change. They include the 32-bit and 64-bit maxima, an offset one beyond the last valid start, and an exact offset after the lowercase expansion of U+0130. The independent Python standard-library literal-regex oracle passed all ten replacement cases at 02:58 UTC. The final live Rust source passed the pinned syntax check. The mounted crate’s normal unit test and exact refreshed browser capture are pending.

At about 03:10 UTC the standalone witness ran under ordinary 256 MiB admission. It compiled the exact live `fold` and `replaced_text` definitions under the pinned compiler with overflow checks enabled. All ten portable fixture calls then passed. This checks executed Rust source in isolation. The mounted PDF crate test and browser capture are separate acceptance steps.
