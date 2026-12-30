# Local AC1018 block-preview sample inventory

Read-only inventory runs 20261228T032850329Z-8538-yqd1t2 and 20261228T032912095Z-9468-b9bwvx inspected named .dwg/.DWG files in all non-generated source roots of the semio workspace, the ticket tree, and the separate dwg.semio-tech.com workspace. No file had an AC1018 signature. Scans excluded dependency directories, caches, Git internals, generated output, and the local Users tree; files without a .dwg extension and nested hidden directories were not classified. Signature inspection alone does not establish whether an embedded preview exists or whether any source is genuinely authored.

The full local matches, relative to the semio workspace, are:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/🖼️assets/🏛️architectural/🏛️architectural.dwg`: 148638 bytes, AC1024.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🖼️assets/🏛️architectural/🏛️architectural.dwg`: 148638 bytes, AC1024.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🧪️example/🖊️.dwg`: 22 bytes, AC1024; not a complete drawing.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/✂️truncated/🖊️-truncated.dwg`: 11 bytes, AC1024; truncated.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🪄️wrong-magic/🖊️-invalid-magic.dwg`: 22 bytes; invalid magic.

The ticket's existing `dwg-oracle.md` describes a separately sourced 187890-byte AC1018 example, SHA-256 e72d5e86d5d36d64b08822fb25a46079f592fd895a6157b1b8d9b07775e06108, previously held under generated output and now removed. It records an independent drawing read, not a verified BLOCK_HEADER preview witness. No external files were fetched in this inventory. The checked-in BLOCK_HEADER fixture frames are synthetic records rather than complete independently authored drawings; their nonempty preview bytes are not evidence of valid picture encoding.

A further ticket-tree scan including nested hidden directories (run 20261228T034249058Z-45974-vdhmo6), still excluding generated outputs and dependency/cache trees, found no additional .dwg/.DWG files.
