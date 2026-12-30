# 🖼️ Typed graphic retention progress

No typed graphic round trip was implemented in this pass. Typed import still issues the existing missing-content notice and requires explicit loss acknowledgement. No source changes were retained.

The typed object decoder peeks at the graphic presence bit and passes the body through separate BLOCK, INSERT, and VIEWPORT decoders or the shared entity decoder. Opaque entity graphics remain owned by their opaque record. The common schema is shared across typed bodies, while the read and write code is split across multiple packages. A safe implementation must preserve the presence bit and bytes through each path, propagate the original DWG layout, and compare a normalized complete snapshot witness at save, including header and linked objects. A mismatch or foreign version must retain explicit loss handling.

The existing bounded graphic reader can parse the bytes, but changing the skip path to allocate the bytes without storing them would not advance preservation and was discarded. No tests were run in this pass.
