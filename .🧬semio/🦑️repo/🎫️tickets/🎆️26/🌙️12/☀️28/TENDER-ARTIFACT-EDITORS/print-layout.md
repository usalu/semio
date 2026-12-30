# Illustrated Layout snapshots

Tender can append one A4 graphic page per selected position image. Each page has a localized caption with the item code, title and original filename. It uses a native, unlocked Layout image frame with a local image link. The bill's ordinary text pages retain their existing content and order. The frame fits the original aspect ratio inside the A4 margins.

Native PNG proxies retain the input pixels when their dimensions agree with the prepared raster. Other supported inputs use the prepared JPEG proxy for Layout's editor and export renderer. The original filename and exact bytes remain recoverable, including for graphics whose proxy uses another format. The graphic manifest associates each image with the tender item's stable ID. A user's Layout frame moves or resizes survive later quantity edits. Caption text updates when Tender changes its item title or code.

Import verifies bounded raster payloads, local image links, item identities, text bindings, and a single visible placed frame for every Tender graphic. It rejects missing links, external proxy URLs, or detached graphics. The browser remains responsible for creating the prepared raster.

All 12 targeted Layout and PDF regression tests and strict TypeScript checking passed. The native Layout reader and writer round-tripped the illustrated snapshots, including the editable frame and original bytes. Ajv validated the illustrated document against Layout's native snapshot JSON Schema. Sharp and Pillow independently decoded the embedded PNG and JPEG, and a Pillow rendering of the two graphic pages verified caption association and placement within the A4 margins. This verification exercised the Layout native JSON boundary. It did not launch the standalone Layout editor.
