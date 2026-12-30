# Shared read-session source ancestry

Held source bytes previously returned before admitting source parents to the new capture ledger. A replacement parent could consequently be recorded as if it had held the retained bytes. The session now retains first observed directory identities; every held or fresh file read admits its parents, and direct reads without a capture ledger verify their own ancestry before returning. Release clears the directory observations. Same-directory edits still serve held bytes.

Native red run 20261227T063200993Z-37353-ze1f1h reproduced the original capture failure and the new direct-read replacement failure. Native green run 20261227T063450223Z-46056-nb2iic passed 12 tests, 101 assertions across five test files: cold capture, verified replay, partial repair, captured directory and observation paths, parent replacement for held and new sources, retained bytes, concurrent readers and generation budget. SQLite independently checks the language-neutral budget fixture and filesystem inode checks confirm the replacement. The recognized test bridge makes the existing session suite discoverable by Bun.

The repository-wide release and promotion are owned separately and are not asserted by this focused run. Failed attempts to run the session suite from a hidden generated harness or test preload were runner discovery constraints, not product failures; the discoverable bridge subsequently ran all three session tests.

Source receipt at completion (shared worktree may continue to change):
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts: 9f0e8f1f37ea3b8a1f9b942fa225de365c19e5530de4d36733eef0ab08fe6f35
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts: 6c2237513ee991da759b9e2a38252060988e77965ca8825764e169193aae78e7
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧊️memo/held-ancestry.test.ts: 2df57518fe582f5c1dd2dd220ce24149595414a652edba00ea558e7cbbef4111
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧊️memo/read-session.test.ts: cb0dbf72d84ca4730632a7b2b37232d5464b45233eaab7a28e4417dd6cacf09e
