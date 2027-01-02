# Current canonical cut and history check

At 06:07:54 UTC the 05:58 serial release descriptor log had 298 lines; its latest recorded events were component description, native journal recheck/read/body and successful compiler-storage verification. No new source cut identity or component result appeared in that log at this observation. Therefore the exact current cut cannot yet be compared to the failed 3d90c618a7cd cut and no native KTX2 or history build verdict follows.

The old cut's local path is no longer present. The saved 05:51 comparison (run 20270101T055137052Z-21687-kwh4xd) reported byte equality for both native KTX2 declaration files and three regression files against that older cut at that time. The native KTX2 regression remains authored, not run; a new cut needs its own five-file comparison and successful component/test evidence.

The live history facade still exports RetainedAtomicHistoryPrepared and AtomicHistoryBatch. Its frames module mounts and re-exports the existing prepared module, which defines both names. This narrowly addresses the recorded E0432 names at source level, but neither a current frozen cut nor compilation has been verified. No additional import failure was established from this limited inspection; it is not a compiler or complete extraction audit. No builds or watchers were started.

## New cut 6d20c4ea3c82

Full digest reported by release: `6d20c4ea3c8283ac65d97d8141f7c1a91e358176a2e06c3a69acd0ff48b1b169`. Read-only direct byte comparison against the live tree; these observations do not establish later source stability or compilation.

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs`: equal; live SHA-256 `3502789fd8683701a9fb3eaa31c707cca47874c36cc9587275420b11ed322cc6`; cut SHA-256 `3502789fd8683701a9fb3eaa31c707cca47874c36cc9587275420b11ed322cc6`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎮️commands/📥️import/🦀️.rs`: equal; live SHA-256 `0c96aa29c92c1a1a2050627eeeb42e90aec6cba8e3627436182e91ae2bb38e2f`; cut SHA-256 `0c96aa29c92c1a1a2050627eeeb42e90aec6cba8e3627436182e91ae2bb38e2f`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎮️commands/📥️import/🧪️tests/🔬️unit/🦀️.rs`: equal; live SHA-256 `cf30ac1507fbdb9e67961a20f2192c39e7881098a44acdc93b95574b21d00b5a`; cut SHA-256 `cf30ac1507fbdb9e67961a20f2192c39e7881098a44acdc93b95574b21d00b5a`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🔬️unit/🦀️.rs`: equal; live SHA-256 `924fb3307e4a7a4fdadd4b10a71e6fcbf2f76fb3059b03ac1f070e67162bc89f`; cut SHA-256 `924fb3307e4a7a4fdadd4b10a71e6fcbf2f76fb3059b03ac1f070e67162bc89f`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🔬️unit/external-ktx2.json`: equal; live SHA-256 `8983d68c1b7b8c9d53b5e73c32b1ab334a0cbe81063dcbcf6dbe1df4b7a8760b`; cut SHA-256 `8983d68c1b7b8c9d53b5e73c32b1ab334a0cbe81063dcbcf6dbe1df4b7a8760b`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs`: equal; live SHA-256 `282eb7c3f796ad58252a290e94f3e4675201e5b3b19d2536ceae9305002710a2`; cut SHA-256 `282eb7c3f796ad58252a290e94f3e4675201e5b3b19d2536ceae9305002710a2`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🦀️.rs`: equal; live SHA-256 `7b497b60027261c949deb0ea6672f47920d050679e06bd3382d95985ba77a718`; cut SHA-256 `7b497b60027261c949deb0ea6672f47920d050679e06bd3382d95985ba77a718`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🧩️prepared.rs`: equal; live SHA-256 `f1a4ac3f005c226939e86298fe66ec72e607534e1a40e0c9fb76f137fc885f8a`; cut SHA-256 `f1a4ac3f005c226939e86298fe66ec72e607534e1a40e0c9fb76f137fc885f8a`.
- `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🗃️utility-tool-and-document-actions/🦀️.rs`: equal; live SHA-256 `d54256a9314a73e2795dbb30cf37044054c60dc8e712fdcc39420517655e719a`; cut SHA-256 `d54256a9314a73e2795dbb30cf37044054c60dc8e712fdcc39420517655e719a`.
- Cut `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs`: RetainedAtomicHistoryPrepared=1, AtomicHistoryBatch=1 occurrences.
- Cut `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🦀️.rs`: RetainedAtomicHistoryPrepared=1, AtomicHistoryBatch=1 occurrences.
- Cut `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🧩️prepared.rs`: RetainedAtomicHistoryPrepared=3, AtomicHistoryBatch=4 occurrences.
