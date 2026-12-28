# Replay cursor boundaries

An unset cursor follows all steps. Previously, stepping forward at the end converted that unset cursor to a fixed step count. Adding a step then left the preview behind. Stepping backward on an empty timeline had the same effect. Relative stepping now emits no cursor mutation when the displayed position cannot change, preserving follow-all. The stepper, relative step command, and typed navigation share this rule.

The language-independent cases cover forward, backward, zero delta, and a valid backward move. The Rust test checks the relative and dedicated step commands and typed forward. A targeted repository test was requested but cancelled after capacity and sealed-entry promotion blocked it, to avoid competing with the release graph build. The cases express application-specific cursor semantics, so there is no independent third-party behavioral oracle.
