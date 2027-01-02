# External KTX2 sidecar intake

The production glTF document request accepts GLB, glTF, ZIP, BIN and ordinary image companions. Its corresponding file-drop port repeats that extension list. Both lists omit `.ktx2`. This prevents reliable selection of the external companion through the filtered chooser and excludes it from dropped folders and file sets. The existing packaged decoder recognises KTX2 by signature and supports Basis Universal preview. Image replacement is a different command domain with its own supported formats.

The neutral sidecar fixture names `scene.gltf`, `geometry.bin` and `colour.ktx2`. glTF Transform generated the separate files and re-read their exact texture bytes. Khronos Validator reported zero errors for the root and its external resources. The run `20270101T052226731Z-84815-zliozr` generated 954, 60 and 600 bytes. The smoke's input-only command is `--check-basisu-sidecar-input`. It validates the fixture independently of the unverified picker behavior.

The required production change is to source the chooser extension filter and the drop port from the same declared document extensions and include `.ktx2` there. The cut in progress predates that native change. Its mounted release verifies live hashes for all recorded component inputs against the frozen cut, so changing the native declaration now would require a new component cut. This turn kept the active native release inputs intact while preparing the external-resource regression. Neither the chooser nor the drop has passed with this fixture yet.

## Mounted declarations and checks

The editor now shares one document extension list between chooser and drop. It includes `.ktx2`; the chooser also advertises its MIME type. The independent image replacement request retains its own filter. The packed smoke now checks the actual picker filter and opens the three-file glTF document with its KTX2 companion, then keeps the existing thumbnail and byte-preservation assertions.

The declaration check failed before the change and passed afterward (`20270101T052505865Z-37733-3ojbwm`, `20270101T052536945Z-68245-bg0557`). Strict smoke TypeScript passed (`20270101T052536959Z-68248-q760hk`). The 31-case drop port suite passed, including a dropped nested KTX2 path that stays in the same import group (`20270101T052909206Z-77323-hg4m3n`). Native direct/ZIP/export regression and independent expectations are in [external package coverage](external-ktx2-package.md). The native and packed browser verdicts are still pending.
