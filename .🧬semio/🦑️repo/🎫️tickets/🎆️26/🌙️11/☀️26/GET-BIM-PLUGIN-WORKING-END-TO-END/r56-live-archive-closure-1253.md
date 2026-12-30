# R56 live archive closure and size admission

The BIM renderer linker found two missing live imports at 12:50 UTC while the verified release plan was waiting for execution memory. The missing `archive-pair` and `archive-size` modules are owned by the Shell document backbone. An authenticated peer read found two different implementations alongside the byte-identical hub-port parent on g1-m06 and g1-m18. The parent digest was `983a24bb5421211e28c71d3d18c195b9fd273a184cdf6152fdb75966cc1cbec2`.

Both modules and their owning test appeared in the live checkout during inspection. The exclusive recovery write preserved the concurrently authored files. Its original two focused tests passed with 10 assertions (`20261228T125235174Z-91612-rkgdwh`), and the renderer linker accepted 2,436 modules with zero unresolved imports (`20261228T125235164Z-91613-onqaou`).

The raw-pair path still copied both payloads into number arrays before archive admission. The added test reproduced that ordering weakness (`20261228T125259259Z-92516-ba3fhr`). The path now checks the same canonical wire size before copying and retains each source in its own bounded-width typed buffer. The already framed archive path keeps the existing decoder. All three focused tests passed with 15 assertions (`20261228T125310139Z-92968-lsj5p1`), including independent buffer ownership checks by mutating the original inputs and byte-for-byte comparison through Node Buffer.

The live release entry still linked all 2,436 modules with zero problems after the size admission change (`20261228T125324931Z-93787-5re0oy`).
