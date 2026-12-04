# Raster Live Browser Verification

## Served guest identity

Both activated loopback servers returned HTTP 200 and served the same byte-for-byte receipt as the authoritative Raster browser head. The receipt is generation `8e38d81b66343a37f6e61d33`, prototype `wasm32-wasip2`, 333,434,068 bytes, SHA-256 `d1723b3d0302d5090d498625014957c5e9be42850d3e2eba59ed0108a35fc1d1`. Its source tree digest is `fe5c084fcf194a7a285ad8ca6f6e80f8970209fd96e9d1b188f91b9c66d32016`. The WGPU server separately served renderer JS SHA-256 `0058533f34073f0a1b893c59d52bd87036d125b01ebdce8e497fa6e4fbaedb85` and renderer WASM SHA-256 `9e0b3df5f91d9066a03bb88475a55e3faf906b79370b59e5c006b20b8f9a28ab`. The renderer was captured from the registered published artifact by the normal local launcher.

## React PNG import and export

On the clean 6081 origin I chose No example and used the actual Transfer PNG picker on the 4,196-byte, 32 × 32 fixture. Composite and Navigator both rendered its green pixels. Transfer → Export PNG completed the actual browser download event and returned `image.png`. The exported file is 1,050,436 bytes and has SHA-256 `09eccc0527e5d7cb16b31b54f0b593fd06908e9eecc65f249f4c6e0ab5bfe6ce`.

The independent pngjs oracle verified all 1,048,576 RGBA samples of the 512 × 512 document. The original 1,024 pixels exactly occupy x=240–271 and y=240–271. The remaining 261,120 pixels are transparent black. The original remains an editable imported layer, and export did not replace the live raster document. The full-canvas oracle takes dimensions as explicit arguments and constructs the expected placement from the independently decoded fixture.

## WGPU painting and history

Demo rendered its emblem in Composite and Navigator. In the actual Artifact panel I selected Backdrop, activated Brush, and dragged across the Composite image. History recorded a nine-point stroke and a separate one-point dab. Both live raster documents switched from `semio-emblem` to `image-82bd430356838367` after the stroke settled. The real blue stroke rendered in both panes. Undo through the History command tree restored `semio-emblem` in both panes and removed the stroke. Redo restored `image-82bd430356838367` in both and the same visible blue stroke. The visual check was at the median Composite stroke area and its corresponding Navigator region. WGPU example menu activations in the edited document kept Demo selected in this run.

## React examples and document export

A clean tab switched from Demo to Emblem Study from the actual Example selector. The Emblem pixel layer was available and the new image rendered in both panes. Transfer → Export Document completed the actual browser download. Its archive is 1,049,410 bytes with SHA-256 `687f9d27b67839db1d72d378e91866e1db06f40006f705dc555604872f8b66f2`. Two reopen attempts using the real file picker on 6081, including a clean localhost origin, did not restore the Emblem document within the observed 15-second windows. This leaves an archive reopen check outstanding for the current browser guest. The earlier guest did restore an independently verified archive through its separate local-origin verification.

## Archive diagnostic checkpoint

The archive passed the public document archive decoder and re-encoded byte-identically. Independent Python framing verified the SEM parent pack (1,049,143 bytes), SPR control (260 bytes), no embedded members and exact end of file.

On the loopback metadata trace, the real archive reached Ready with all 1,361 load steps paid. Before replacing the displayed document, the shell read its local identity and exported its old archive successfully. Local keep advanced to 1 of 5 and then failed before attachment. The last progress observations place the failure after admission and before a successful persistent write. The trace did not record a completed import. This separates current archive decoding from the shell's attempt to keep the already displayed document.

## Successful archive reopen

The bounded confirmatory trace returned `natural-file.invalid-request`, before its write call. The attempted origin used the ticket-generated root I selected for PNG testing. Its 128 UTF-16 units plus the implementation's reserved archive-storage suffix of 134 required 262 units. The admitted allowance is 256. The short mount `/private/tmp/rx18/r` is part of the ticket-owned sparse image and projects to 153 units. An Nx launcher returned EPERM while preparing its derived namespace. The native repo execution backend then started the same supported React target with the short storage root on 6082. Its actual HTTP receipt matched generation `8e38d81b66343a37f6e61d33`.

In a new browser session on 6082, the actual Demo loaded first. The same browser-exported archive was selected through the ordinary Transfer → Import Document file picker. The 512 × 512 Emblem document reappeared with its original red/orange artwork in Composite and Navigator, and the Emblem pixel layer was selectable. A new Brush gesture on that layer entered the image-editing operation; its terminal pixel change was not captured before closing the temporary tab. The earlier WGPU stroke, Undo and Redo completed with verified pixels and image IDs. The React example selector still named Demo after the document import, while the actual mounted layer and both panes showed Emblem.

## WGPU example retry

A clean 6162 WGPU origin used the same independently verified guest receipt and a short ticket-backed data root. Selecting Emblem Study from the actual rendered example menu changed both Composite and Navigator from live document ID `semio-demo` to `emblem-study`. The two panes rendered the installed example and the browser reported no console errors. The test only changed example selection. Earlier painting and history proof used the same guest in the previous WGPU origin.
