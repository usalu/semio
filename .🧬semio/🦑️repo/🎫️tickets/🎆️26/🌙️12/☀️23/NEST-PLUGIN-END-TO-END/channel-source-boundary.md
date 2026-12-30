# Channel source boundary

The channel root included `👥️presence-roster/🦀️.rs` directly despite already depending on `semio-os-channel-presence`, whose library root is that same file. It now imports the existing crate as the local presence module, preserving the public and testkit re-exports and the single implementation.

`repo limits` measured the channel host source closure at 4,071 active lines in 21 files before the change and 3,906 in 20 files afterward, under the 4,000 limit. It separately reported stale root lockfile entries for the existing presence crate and dependency; the coordinator owns lockfile repair. The existing companion presence-roster ownership regression was submitted through `repo test-rust`.
