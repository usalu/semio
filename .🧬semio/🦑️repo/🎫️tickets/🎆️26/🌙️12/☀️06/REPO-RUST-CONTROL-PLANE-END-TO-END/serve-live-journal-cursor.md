# Serve Live Journal Cursor

Native wait and log follow now retain the observed generation, the opened journal, and a cursor over complete records. An idle poll performs no journal replay. When bytes arrive, the cursor reads only the new suffix and preserves an incomplete row until its newline arrives. The append-only extent is checked against the journal limit, and a detected shrink terminates that watch. The one-shot projection still accepts the same bounded input format.

The cursor checks cancellation between buffer fills and preserves its unread input if cancellation interrupts a row. A wait refused by the cursor returns the localized journal diagnostic. A log follow still exits through its established cancellation handling.

The language-neutral fixture covers an unfinished start, completion on the next append, a malformed row, idle polls and terminal settlement. SQLite independently identified complete new rows and the TypeScript reducer projected their lifecycle. The combined serve suite passed 38 tests and 497 assertions. The focused fixture and bilingual catalog checks passed again after the Rust cancellation changes. The mounted Rust regressions cover real append and truncate behavior and resumption after interruption in a two-byte buffer. The scoped Rust sources parsed and passed the whitespace check. The mounted native cases remain unrun.

The standalone Rust harness was withheld twice when admission headroom changed to negative before launch. The managed install remains active and the previously queued CLI tests have no verdict. The active install captured its source before this change. [Install state](dec20-install-terminal.md)

A later normal sample had 657 MB of effective headroom. The isolated Rust harness then compiled the production `EventReader` and passed the neutral append and idle cases, raw framing, cancellation and resumption, and extent refusal. This proves the bounded reader itself. The mounted command and filesystem integration cases still need to run.
