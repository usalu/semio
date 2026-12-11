# Package DB Range Adoption — 2026-12-10

The filesystem executor’s existing PayloadGet now owns the private PayloadRangeRead for its operation and reads at most one DB I/O page per scheduler turn. The space-authorized Hub blob GET adopts it through the existing DB PayloadStorage, and shares the same payload path and backend with its PUT and HEAD. Existing operation and backend close paths release the retained source. Missing payloads retain NotFound behavior. The HTTP route still checks space policy and verifies returned bytes against the address before streaming, with its existing maximum.

Changed files:
- 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/📁️fs/💽️fs-storage/📦️payload-stage.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/📁️fs/💽️fs-storage/🧰️fs-executor/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/📁️fs/💽️fs-storage/📨️fs-task-executor/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/📁️fs/🧪️tests/🔬️unit/🦀️.rs

The added filesystem integration test uses the existing neutral payload-stage fixture, including its independently established BLAKE3 address and range bytes, through PayloadStorage put/get. Existing stage tests cover range validation, bounded chunks and staged-session cancellation. These do not prove a live HTTP route, a Store-qualified Package session, streaming upload, GC fencing, arbitrary-size payloads, or non-filesystem backends. Those remain separate work; HubBlobStore is not used by this change.

The remote-only repo test-file request failed before execution because the remote cache rejected this machine’s credentials. A fallback repo test-file request is in progress; no successful Rust compilation or test is claimed until it finishes.