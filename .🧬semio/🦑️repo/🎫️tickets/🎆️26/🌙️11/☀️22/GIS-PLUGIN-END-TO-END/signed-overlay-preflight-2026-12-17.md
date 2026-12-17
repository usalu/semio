# Signed Overlay Preflight

The exact signed Hub attempt reused the GIS3D cut `96988590a192ea693d6467316d4acdf886c36b63b075eef9943e791a571dc3d4`. Its signed preparation flow copied and verified a private overlay before finding a generated link that escaped. The run did not proceed to signed GIS acceptance.

A read-only streaming check verified the retained rows against that SHA-256 digest and projected each link at the repository's compact overlay location. All six non-`node_modules` links escaped. They were the `dist` and prototype output bindings of GIS Map, GIS Terrain, and DIN 4108. The cut is unsuitable for signed replay.

The retained Hub route now checks the held cut's authenticated rows before materialization, with the original copy and post-copy verification still in force. The new check happens while the original cut and control are held. The signed route's fresh capture already excludes generated output links, so it remains the valid route for obtaining a new cut.

Preflight streams the 46 MiB receipt through the checkout owner's bounded UTF-8 reader, preserving exact SHA-256 verification, forward progress, and cancellation of pending reads. It neither allocates a receipt-sized buffer nor retains an array of its rows. The scoped Hub and streaming tests both passed, with 13 assertions.
