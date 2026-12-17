# Archive cancellation poll responsiveness

The archive driver previously always waited 32 ms after a pending/running response even if its exact abort signal fired during the response or wait. The driver now records whether cancellation had already been observed at the beginning of the turn, and supplies the signal to the delay only for a newly arriving abort. The delay clears its timer and listener on either completion. After a cancellation has been observed, including a refused Cancel, subsequent polls still wait 32 ms and a genuine ready terminal still wins.

The language-neutral `poll-wakeup.json` fixture covers ordinary pacing, a newly arriving abort, an abort during a response, and already-observed abort pacing. Independent Vitest fake timers exercise the real timer helper and an actual `ArchiveTransfer` with scripted frames: initial red `20261216T015013437Z-27545-yabop5` had three intended failures and two passes; after the patch `20261216T015053550Z-31938-u4wg3j` passed all five, including refused cancellation, pacing and ready acknowledgement. These tests do not establish that a real native cancel wins a race against a committed load; a clean managed browser recheck is pending.

The Rust `📡️spr/🧵️channel/🚚️archive-load` equivalent is a transport-free cancel/poll/ack state machine and does not own this 32 ms scheduling delay. No Rust change is indicated at that layer.
