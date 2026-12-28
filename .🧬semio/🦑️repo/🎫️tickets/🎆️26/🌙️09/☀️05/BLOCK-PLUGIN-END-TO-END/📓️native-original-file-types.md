# Native Original Media chooser

The WGPU Shell now passes the actual request accept filter into native selection, then rechecks the chosen filename before opening a file. Block3D requests `.sbrep` and sends it as `application/octet-stream` through the retained transfer. Known image types keep their own media type. An extension mismatch is refused before opening the file.

The fixture `🧪️native-original-file-types.json` covers the Block filter, uppercase extensions, Draw PNG, exact MIME and image wildcard, and rejection. The focused run `20261228T130500237Z-65764-c052a2` compiled the live Rust classification and file-opening functions, compared expected media metadata with Python's MIME database, and read the complete bytes from the resulting native handle. The original implementation failed the fixture before the fix. Syntax checks also passed. The full mounted native Shell picker and drag-and-drop journey remain unverified.
