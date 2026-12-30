# Find and Replace with a remembered query

Replace All accepts an explicit empty replacement and option changes when a command reuses its saved query. Omitting the replacement still uses the saved replacement. Completion counts the edits it publishes, including case changes, and excludes matches whose text was already identical.

The language-neutral fixture `remembered-replace.json` covers empty replacement of ASCII and Unicode strings, saved values, explicit whole-word and case options, and an unchanged exact match. The authored Rust path previously substituted the saved nonempty replacement in `20261228T094052853Z-28962-4wzmas`. The updated path matched the JavaScript regular-expression oracle across all five cases, with eight actual edits, in `20261228T094140488Z-30919-hxngqz`. A Rust editor-command unit test consumes the same fixture. The mounted command suite and inclusion in a release remain pending. The change postdates the active reduced proof cut.
