# Document tree selection

The document tree previously serialized every frame ID into the row target. A group that exceeded the fixed list capacity lost its click action while retaining its inline rename action. A linked file with enough references could make the entire visible links section fail assembly.

The group and linked-file rows now send only the authored identity and the group's page identifier where applicable. A retained Layout action resolves those identities against the current snapshot, using one indexed traversal for nested groups and preserving authored frame order across pages. It emits one typed interaction write on the local selection lane. Missing or empty targets produce no write. Link reference presence is indexed once when the links window is rendered.

The independent SQLite oracle produced the expected 512 group frames and 360 linked frames across two pages. A real rustc witness compiled the authored member traversal and retained dispatch branch. It checked the exact IDs and order, one typed interaction write, no write for a stale target, and 37- and 21-byte row requests. Ajv validated the action contract. The regression was reproduced in `20261228T050937308Z-78029-r94ldy`; the final witness passed in `20261228T051923685Z-41533-wv8hvk`. The two-language action table, argument bridge, retained tool list and interaction lane are checked by the witness. The framework-pinned Rust grammar parsed the seven production source files in `20261228T051432574Z-11570-8zntoa` before the final typed interaction branch. The mounted plugin/browser test is pending.
## Keyboard navigation within groups

The keyboard traversal formerly expanded an early frame outside the entered subgroup into the outer group. That marked the subgroup's frames as already encountered and could jump outside the subgroup instead of selecting the next frame. The extracted editor command reproduced this on the 640-frame corpus in `20261228T055725199Z-61431-02hyxo`.

The traversal now resolves the entered group once and cycles through its frames and child groups in reading order. An explicit leave-group command returns to the outer scope. It tracks covered frames by ID and borrows frame IDs until it chooses one unit. The pointer and keyboard commands share the same group-membership traversal.

The neutral keyboard fixture tests forward and reverse traversal, reverse wrapping at the first child and forward wrapping at the last child. The extracted Rust command and independent SQLite result matched in `20261228T055812311Z-66756-bmg27n`. The repository test adds reversed paint order to verify that visual coordinates determine the reading order. That test still awaits full native execution.

The final traversal stores one identity per focusable unit and resolves a frame list only for the chosen group. The same fixture now also exercises selecting an entire 256-frame child group from its parent scope. The native source witness and recursive SQLite selection agreed in `20261228T061104685Z-8911-d1m1va`.
