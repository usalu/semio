# Original Wire and Store Route

The schema in replication/📡️wire/🧬️original defines original open, pull, cancel, progress, open, page, missing, closed, and typed error messages. New wire tags are client 8–10 and server 13–18; earlier tags are unchanged. Link identifiers are bounded by 256 UTF-8 bytes, pages by 16384 bytes, and new counters by the JavaScript safe integer range. The request names the authenticated socket's document and supplies its committed frontier.

Native and browser Store actors route one request per socket through a mailbox-owned eight-frame channel. Routes correlate request ids, close on socket epoch loss and queue overflow, and select only the actor's current server frontier while live. A dedicated cancellation slot drains after the normal mailbox FIFO so cancellation remains possible when that FIFO is full.

The neutral fixture specifies exact bytes, decoded values and malformed inputs. The TypeScript codec passed the fixture and the third-party Ajv schema validator using the lightweight Node runner. Rust wire and mailbox tests were added but not executed because existing native builds are queued behind the host capacity floor. The full Hub/Store/browser integration and cross-platform execution remain unverified.
