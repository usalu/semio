# Recovery from a Local Session Record

A read-only exact-content search of 45 workspace session JSONL files hashed 1,473,382 string values and found one match for the 18 unresolved digests. The search did not reconstruct patches, strip output wrappers, decode embedded encodings, or search every possible local or remote history. The 13 files under the available Claude file-history directory had no exact digest match.

The session record contained the exact 5,540-byte content for `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/funded-retirement-interface-2026-12-20.md`, SHA-256 `c1bd608824ab219859d6366149c1cc453255b517e131e2d6efd1bd0e006b1e75`. `🛟️recover-session.ts` placed it using the replica lost layout in `.cache/f/lost/1797800502549-87b8c54de282/` without changing the live file. A separate read verified the manifest path, size and digest against the payload. This is a recovery copy, not a semantic merge into the live or remote file. Seventeen of the original 18 exact digests remain unresolved.

After the next refresh, both the original guard and the login-service guard held 487 recovery directories. An independent lsof check confirmed that the login-service guard holds the newly created recovery directory. The live file and remote work were not overwritten.

A read-only comparison found the live report differs from the recovered revision: the recovered report describes earlier design and unimplemented stages, while the live report describes subsequent implementation and test results. The ledger records the recovered content modification time as 09:03 UTC; the observed live file modification time is 09:33 UTC. Modification times and text alone do not prove complete semantic inclusion, but replacing the live report with the recovered version would discard newer work and reintroduce obsolete statements. The exact recovered copy remains held separately.

A second session-log audit tested 816,190 newline-adjusted, output-suffix, fenced-block, heredoc and added-file candidates across the same 45 workspace session files; none matched the remaining 17 digests. No malformed lines or over-limit strings were reported. It does not reconstruct arbitrary patches or find every possible embedded representation.

A later read-only inventory found no Codex sessions whose recorded working directory was a subdirectory of this checkout and no Claude project directories with the matching checkout-subdirectory prefix. This rules out only those additional local session locations, not sessions recorded under other paths.

A later local metadata scan examined 1,247 `.lost.json` records without parse errors. The sole matching digest among the 18 historically listed candidates was the already recovered session copy above; it was rehashed successfully. This does not resolve or prove loss of the remaining 17 candidates.
