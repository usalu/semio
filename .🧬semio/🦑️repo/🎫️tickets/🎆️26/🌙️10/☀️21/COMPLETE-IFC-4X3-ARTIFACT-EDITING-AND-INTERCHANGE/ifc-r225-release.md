# IFC editor R225 release evidence

R225 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,537,566 bytes. Inventory SHA-256 is `07882e20bac43dd8a4100b1cff39869f9f4b25e1d363a07a0b154e82b1d9bb34`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

IFC4.3 users can edit the radius and height of a supported privately owned upright solid circular column in one reversible operation. The editor checks exclusive extrusion and circle ownership, selection, source revision and the rebuilt preview before committing. Chromium verified an atomic two-row edit, unchanged neighbor, real preview change, exact Undo and Redo, reopening, English/German draft continuity and refusal of zero radius. IfcOpenShell 0.8.4 independently decoded the actual browser download with radius 0.3 m and height 4 m for the edited column. The neighbor kept its radius 0.3 m, height 2 m and original rotated placement. The independently viewed download SHA-256 is `fb0c0309295f64ea9feae04d1b0850fc34a97c68bf4a56c378ac6785b3f89442`. [Round column source and oracle](ifc-round-radius-plan.md)

Equivalent numeric spellings such as 0.20 and 0.2 preserve original native bytes and leave no geometry draft after applying. Equivalent rectangular dimension and placement values leave no false navigation prompt or history event. Changed and blank numeric drafts still protect navigation. Chromium reproduced the existing rectangular warning on R224 and verified the corrected behavior on R225.

| Verification | Run |
| --- | --- |
| R224 rectangular false-draft regression | `20261229T182906097Z-69601-0vwtaf` |
| Neutral ownership, atomic diff and no-op | `20261229T182441936Z-2643-sqpjcj` |
| Independent actual Chromium download and final digest | `20261229T182600054Z-23960-wu63jz`, `20261229T182953692Z-79130-u96h0r` |
| Combined strict TypeScript and two-build authentication | `20261229T183008970Z-82096-78z75y`, `20261229T183020978Z-84622-vn28zb` |
| Exact combined Chromium, ten tests and 134 assertions | `20261229T183122931Z-96742-uoyud9` |
| Source install, ordinary build and ordinary TypeScript | `20261229T183147685Z-568-kdtijq`, `20261229T183155135Z-1574-2ghbm6`, `20261229T183155449Z-1576-rhwgop` |
| Ordinary build byte match | `20261229T183201956Z-2185-tosfxz` |
| Stage and independent installed byte comparison | `20261229T183206437Z-2513-a4jf1u`, `20261229T183210426Z-2879-8iljsu` |

The exact Chromium sweep passed 137 tests and 1,354 assertions across 109 files (`20261229T183155439Z-1578-hqlgpk`). Independent verification matched the case code SHA `18d116bfe6ea97c4a58ee5799ebca2ccbceca2069bbb6534dc80aef37837bff8` (`20261229T183515164Z-19241-o1frfx`). The previous R224 sweep passed 133 tests and 1,300 assertions across 107 files. Ordinary dependency recovery ended with its owned funded-retirement journal still unsettled. Ticket-local packages pinned to the repository lock continue to support release verification. Managed native compilation and authenticated shared editing are open. [Production gates](ifc-production-gates.md)
