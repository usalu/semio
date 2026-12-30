# Worksheet append physical insertion proof

The failed cut and live inventory lacked the physical part insertion index required by worksheet-append-layout. The ordinal is separately parsed from the worksheet target name and is not the physical slot. The existing inventory cursor already bounds-checks shape.part.index; it now retains that exact value as part_insert_index in the certified inventory.

The existing Rust inventory test and language-neutral fixture now exercise physical index 0 and ordinal 2 separately. A red structural check refused the missing field (20261228T114930670Z-84489-yy06vm); a SQLite independent ordinal/index oracle plus structural check passed (20261228T115026758Z-86953-n1bxfc). The bounded source scan found only the updated constructor (20261228T115035625Z-87191-u1nxji). Rust compilation and the owner test were not run because active compiler work is reserved; these remain required.
