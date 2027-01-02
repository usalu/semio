# Peer source recovery

Both canonical paths were absent with existing parents. Sanctioned `repo fleet mesh call read` on g1-m10 and g1-m14 returned identical bytes and the expected SHA-256; each was created with exclusive no-overwrite and read back byte-for-byte.

- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/➕️normal/🧭️host/🪝️pointer-commit-steps/retained-selection-rollback.rs`: 1840 bytes, SHA-256 `b62ad4958ed53429cc103a6ba95146404e0a3aec943ad6a0f9001398c9ff8c3d`. The declared parent and consumer reference the recovered `step_retained_selection_rollback`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏠️os-host/🎞️native-media/inbox.rs`: 3342 bytes, SHA-256 `1c7fd9222619b85856e7e964bc17181ddc85445e5d5d64aeaeeb937137ad3bd4`. Its declared parent imports the recovered `TransferInbox`.

The local Git index does not list the missing paths; the repository uses independent local Git metadata, so this audit relies on repo limits and matching peer source evidence rather than claiming local index membership. No WebP file was changed, and no build was started.
