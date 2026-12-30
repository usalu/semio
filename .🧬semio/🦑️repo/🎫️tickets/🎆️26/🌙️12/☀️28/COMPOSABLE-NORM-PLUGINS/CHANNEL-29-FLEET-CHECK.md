# Channel 29 fleet check

The g1-server worktree has channel 29 constants in both the Rust channel and the TypeScript request sequence. The authenticated read returned Rust SHA-256 `f6af8dd5df837ec266f810cee0d568569ba499b4cd8ffe11271e4cb7d4de7b6c` and TypeScript SHA-256 `6ba055bd01a0974b77bcd54a2e69ff612a96948d866bcda1d35f73646342e97d`. Its Rust command and frame define the replay coverage variants. The local wire implementations are still at channel 28.

The same donor's TypeScript replay closure comprised 12 files and 154,183 bytes. The local audit verified every donor digest, parsed the TypeScript and JSON, and found five newly added files and seven changed files in `20261229T141639929Z-87031-eattdo`. The source evidence is in the ignored generated directory.

The donor Rust plugin instance and exchange dispatcher each declare a new mounted replay module. Both declared modules were absent on g1-server. The instance module was also absent on g1-m14, g1-m17 and g1-m21. The peer therefore does not yet supply a complete source set for a channel 29 build. No donor files were applied to the live tree. Updating the two version literals alone would advertise the new version without its corresponding wire and guest behavior.

The donor Rust codec sources use command tag 54 and reply tag 36. They change both envelope codecs, the command decoder's owner routing, the frame receiver, and the archive package. The archive owns a new replay coverage wire module. The mounted instance and exchange dispatchers are consumers of the new contract, so both need their implementation files in the same source handoff. The peer inventory changed during inspection and is only a comparison of observed files.

Local replica intake reported a manifest gap and approximately 1.9 GB free against a 4.6 GB reserve. The owned build and queued acceptance checks remain active.

The next authenticated g1-server read in `20261229T142355904Z-22623-8ubaai` found the exchange dispatcher implementation at SHA-256 `46a615f2b0ddd94362940af7ddc1705138bbaafb24478123609498bce5281001`. The mounted instance implementation remained missing. The two local runtime constants still read 28.

Later g1-server reads found a changed mounted instance implementation. `plugin-app-impl` now delegates to `EnvelopeJobs::replay_coverage_turn` in the document envelope staging owner (`20261229T144438694Z-23124-n6fxr1`). The new `replay-channel.rs` and `replay-ingress.rs` are present on the server (`20261229T144530872Z-27319-iyl4ug`). The local lifted store declares `🔏️replay-probe/🦀️.rs`, which was absent locally and on the server in `20261229T145103014Z-54286-7u6mr9` and `20261229T145103014Z-54287-eqvbxu`. The server's parent file has no such module declaration (`20261229T145116577Z-55387-aolz8e`). These cuts use different owner layouts. A complete donor source closure remains unverified, and both local runtime constants still read 28.
