# Renderer neutral fixture recovery

The live source and retained local cuts did not contain Paint2dHost navigator-camera/late-poll.json or TiledMapHost tests/fixtures/window-menu.json. The two owned replica restore dry-runs each scanned 311 records and returned zero candidates; neither wrote files. A separate context-menu fixture with the same filename has a different schema and is not an authored copy.

The reconstructed late-poll data crosses and revisits the 750 ms held-press resync deadline after delayed observations. The menu data uses distinct openings and replies, a specific window and an untrusted surface ID; expected action args retain the feature identity and replace that ID with the mounted surface. These are neutral cases derived from the actual consuming test and owners, not claimed original bytes.

Managed Node Vitest passed all 32 map editing tests (20261228T104651410Z-10500-597d3l) and all 23 Paint navigator tests (20261228T104706528Z-14477-e21rd8). An independent SQLite recursive deadline and JSON update oracle passed four assertions (20261228T104741652Z-22376-ka77n9). No runtime defect was observed.
