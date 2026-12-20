# Playground live import recovery

At 14:32 UTC the live root could not link the sparse-grow export. At 14:34 UTC the normal launch passed root birth and failed its generated stage on a missing Cargo receipt reader. The normal stage, run directly with its ordinary generated-stage request, then reproduced the missing release compiler unit-progress export in run 20261220T143840562Z-46129-gvce67. The same stage completed at exit zero in run 20261220T143940446Z-48732-7d1d9k after the owner exposed that export.

The actual root workspace continued to pass managed offline locked Cargo metadata with 981 packages and 981 members at 14:38 UTC. A Bun static and literal dynamic graph walk then reached 4,138 files. Its one reported absent import is a literal in the string that generates remote probe code. The same owner writes the reported file into the remote action's input directory, so no workspace source file should be present there.

## Source recovery

| Source | Peer evidence | Restored SHA-256 |
| --- | --- | --- |
| Retained Rust worker terminal | g1-m02 and g1-m21, 20261220T143605882Z-39758-quzhdp and 20261220T143605878Z-39757-0002pa | aa5d1075406d3295bfb046ae933c799eeb4ed8f42a3430e6cb12177a5a28cd77 |
| Green generation witness | Same two reads | b836658d6296de26e9f6743ede219732f0ea4fa1f44e936219bd1b3bf41c11a0 |
| Green generation compatibility | g1-m02 and g1-m21, 20261220T143711580Z-42082-sg2xfc and 20261220T143711724Z-42083-b1b8m9 | ec05ceb8550df3f71a4c757bfe062f223f900515d5643760e2cc62e7fed951e4 |
| Funded retirement intent schema | Same two reads | 9dd42f7975f30210c19f0cd1c6941f1559a7e8afe18293149ef4a706025d0bc6 |
| Funded retirement coordination schema | g1-m02 and g1-m21, 20261220T143617343Z-40189-4rzp20 and 20261220T143617343Z-40190-0l3ro4 | 90a918d9b1f0b2cc0e3b6154de9ded51a1afa46f06426a3d970c605c5e3bb609 |
| Funded retirement intent owner | Same two reads | 55471ceda2ba6634061a9a464c32a917da7a7c4422f03c8825d0494960f3b6f4 |
| Funded compiler retirement owner | Same two reads | 4d6d22ee2c893fdd67b92aa351e345fd7f3c00e074032e4d34ee21adc042de7b |
| Dependency image-growth storage wrapper | g1-m02 and g1-m21, 20261220T143816353Z-44803-ykcpfm and 20261220T143816353Z-44802-ycsnox | 70542f6370b0b52113ad65b28057cd24b46bf21589522df9aa839bbf6a9b0cee |
| Dependency image-growth report helper | g1-m02 and g1-m21, 20261220T144003478Z-49075-hkmqsu and 20261220T144003478Z-49076-n36ge4 | 4761138b65be19344ae46af38f638edd715124be034aed668b8264df01c69e26 |
| Dependency image-growth owner | g1-m02 and g1-m21, 20261220T143918619Z-48241-xa2fm1 and 20261220T143918619Z-48242-56i78i | 24d4bc1fd24ab4377e9e19adf2afc37bdfa9082e247fb494796cbb00f0d47ef0 |

The exact 744-byte release progress schema from g1-m02 and g1-m14 matched the initial label-backed reader on this machine. A focused test showed that the active reporter and route had already moved to numeric typed progress. The follow-on audit records the validated contract that replaced this interim schema.

The restored growth wrapper uses the exact peer image-growth owner, which exports the grow operation, registers the bounded open-time remedy, and uses the existing exclusive repository image frame. The Hub build script and dependency CLI now import the same storage wrapper as the build bootstrap. The focused JS dependency growth tests passed 6 tests and 74 assertions, using an independent SQLite calculation for extent and opening margin, run 20261220T144223914Z-51227-dxhxrm. The Green Generation focused tests passed their three existing checks with the Python oracle. Both funded retirement modules imported successfully without opening, modifying, or deleting any image.

[Archive-load source](archive-load-constructor-2026-12-20.md) · [Descriptor reuse](descriptor-reuse-members-linkage-2026-12-20.md) · [Sparse storage import](sparse-grow-import-2026-12-20.md) · [Funded retirement](funded-retirement-mesh-audit.md) · [Release progress](release-progress-contract-audit.md) · [Cargo receipt custody](published-cargo-receipt-2026-12-20.md)
