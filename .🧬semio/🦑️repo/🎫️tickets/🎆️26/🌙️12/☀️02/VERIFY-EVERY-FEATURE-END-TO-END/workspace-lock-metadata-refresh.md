# Workspace Lock Metadata Refresh

Writer scan found only locked FEM Cargo owners, and repo claim who reported all five lock paths available. The metadata-only jobs use a separate retained Cargo home and run one at a time; no compiler jobs are started.

## Cargo.toml

Offline refresh failed; lock changed=True: [tools] cargo waits for machine capacity.
[capacity] grant EJFVJLkC4K0nizxxEtzj7w: older format 2 (this reader: 3); held by pid 69460, isolated instead of refused: counted as 768 MB (size declared by the row) until that process ends, every other admission goes on
[capacity] admitted cargo with 4 of 16 job(s): the host cannot carry more right now
error: failed to download `async-recursion v1.2.0`

Caused by:
  attempting to make an HTTP request, but --offline was specified


## 🧰️framework/Cargo.toml

Offline refresh failed; lock changed=True: [tools] cargo waits for machine capacity.
[capacity] grant EJFVJLkC4K0nizxxEtzj7w: older format 2 (this reader: 3); held by pid 69460, isolated instead of refused: counted as 768 MB (size declared by the row) until that process ends, every other admission goes on
[capacity] admitted cargo with 4 of 16 job(s): the host cannot carry more right now
error: failed to download `async-recursion v1.2.0`

Caused by:
  attempting to make an HTTP request, but --offline was specified


## ✏️s/Cargo.toml

Before SHA-256 c63ab5c901d77f587dfc0cce893b429c380e7098455753ac854524cd98ecec54; after 3e660fdff862295333a9e7cc37bcee1a2b5fe0363c7b507f06a4618296c20905.

Added packages: [('semio-framework-rust-syntax', '0.1.0', ''), ('semio-plugin-decl-child-row', '0.1.0', '')]

Removed packages: []

Dependency changes (package, removed, added): [('semio-framework-compiler', [], ['semio-framework-rust-syntax']), ('semio-framework-mesh-model', ['semio-framework-value-native-owned'], []), ('semio-plugin-decl-surface', [], ['semio-plugin-decl-child-row']), ('semio-plugin-instance-children', [], ['semio-plugin-decl-surface'])]

Locked offline verification exit 0; lock unchanged True.

## ✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.toml

Precheck refused before lock repair: .0 (C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\🖥️host\🔧️engine\📦️packages\🦀️rust)`
    ... which satisfies path dependency `semio-plugin-host-engine` (locked to 0.1.0) of package `semio-plugin-host v0.1.0 (C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\🖥️host\📦️packages\🦀️rust)`
    ... which satisfies path dependency `semio-plugin-host` (locked to 0.1.0) of package `semio-os v0.1.0 (C:\semio\🧰️framework\🛍️products\💻️os\🖥️host\📦️packages\🦀️rust)`
    ... which satisfies path dependency `semio-os` (locked to 0.1.0) of package `semio-s-artifact-note-note v0.1.0 (C:\semio\✏️s\🔌️plugins\🗒️note\🗿️artifacts\🗒️note\📦️packages\🦀️rust)`
    ... which satisfies path dependency `semio-s-artifact-note-note` (locked to 0.1.0) of package `semio-note-mutation-bridge v0.1.0 (C:\semio\✏️s\🔌️plugins\🗒️note\🏭️bridge)`
note: offline mode (via `--offline`) can sometimes cause surprising resolution failures
help: if this error is too confusing you may wish to retry without `--offline`


## ✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.toml

Before SHA-256 ba4100ef819db5b7a1f9bb92e3c3560b1b1404a9a92513b81715ac515c6aacd9; after 9d398f0f8901e0927cb965c7114e226a037a4ddb4d89a8ede3bf6a374a713de9.

Added packages: [('semio-plugin-decl-child-row', '0.1.0', '')]

Removed packages: []

Dependency changes (package, removed, added): [('semio-framework-mesh-model', ['semio-framework-value-native-owned'], []), ('semio-os-store-member-open-store', [], ['semio-os-vcs']), ('semio-plugin-decl-surface', [], ['semio-plugin-decl-child-row']), ('semio-plugin-instance-children', [], ['semio-plugin-decl-surface']), ('semio-plugin-instance-original-typing', ['semio-framework-tool-typing-edit', 'semio-framework-trace', 'semio-plugin-tool-run-operations', 'serde_json'], []), ('semio-s-artifact-stdio-xml-snapshot-document', [], ['semio-framework-value-equality'])]

Locked offline verification exit 0; lock unchanged True.

## Network recheck Cargo.toml

Locked network metadata exit 0. Before 93e068cd27a1a30cb3e49b9f527f2819caf055ed15f62711c6a9da4d93fc3bd9; after 93e068cd27a1a30cb3e49b9f527f2819caf055ed15f62711c6a9da4d93fc3bd9. Added []; removed []; edges []. Locked offline exit 0; lock unchanged True.

## Network recheck 🧰️framework/Cargo.toml

Locked network metadata exit 0. Before 80268e45e448f263ad066d035e4169fdc341caa22fa3e0d8f035d1bc1cc39fc8; after 80268e45e448f263ad066d035e4169fdc341caa22fa3e0d8f035d1bc1cc39fc8. Added []; removed []; edges []. Locked offline exit 0; lock unchanged True.

## Network recheck ✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.toml

Unlocked network resolution exit 0. Before 0c7c89f86ba4c3117d82817f2bb5b88ff476d5658786d2e75eb442e0faf9a8a9; after d8f7db28d7d0dc3d767b91d3312ff764bded92df1c6f6c0f23c72f34bf710f68. Added [('semio-plugin-decl-child-row', '0.1.0', '')]; removed []; edges [('semio-framework-mesh-model', ['semio-framework-value-native-owned'], []), ('semio-os-store-member-open-store', [], ['semio-os-vcs']), ('semio-plugin-decl-surface', [], ['semio-plugin-decl-child-row']), ('semio-plugin-instance-children', [], ['semio-plugin-decl-surface']), ('semio-plugin-instance-original-typing', ['semio-framework-tool-typing-edit', 'semio-framework-trace', 'semio-plugin-tool-run-operations', 'serde_json'], []), ('semio-s-artifact-stdio-xml-snapshot-document', [], ['semio-framework-value-equality'])]. Locked offline exit 0; lock unchanged True.

## Custody limit

The root and framework offline refreshes wrote their locks before Cargo reported the uncached async-recursion crate. Their original SHA-256 values were recorded, but the first script did not retain the pre-write bytes after moving to the next workspace. Consequently the complete initial package and edge deltas for those two locks cannot be reconstructed from this record; the later network checks report only changes made during those checks, which were none. The S and Note locks have full before/after deltas above. All five final locks passed locked offline metadata without changing bytes. A targeted final read confirmed that all five mesh-model rows omit value-native-owned and that root, framework and S compiler rows contain rust-syntax. No manifests or Hub lock were edited by this task, and no compiler was started.

## Hub lock for the warm FEM retry

After disk recovery, the first locked FEM retry refused to compile because Hub workspace manifests and Cargo.lock had diverged. The exact FEM component target resolved offline for wasm32-wasip2 under the same selected feature policy as the warm build. Only dependency edges in eight local Hub packages changed, with no added or removed packages and no source, version or checksum changes. A second offline resolver run with --locked exited zero at SHA-256 35d9574cb1811fe0973489a790380fb606914db3aed9037b1b7ac09fae568773. The warm FEM build and new artifact watcher were started on the reconciled lock.
