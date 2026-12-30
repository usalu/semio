# 🧭️ Cartographer: the world outline redrawn

## What
- `S/🗂️catalog/🗺️world/🔣️.json` redrawn by hand from recalled coordinates of capes, bays, straits and coastal towns: **298 land rings, 48 lakes, 8489 points** (7988 land, 501 lake; before: 127 rings, 27 lakes, about 2500 points). Two decimals, rings closed without the repeated first point, split at 180° (Chukotka, Wrangel, Antarctica over the pole). No data file was downloaded.
- Africa with Eurasia and the two Americas are one ring each (no seam across Suez or Panama); the Black Sea and Azov are reached through a widened Dardanelles, Bosphorus and Kerch strait instead of being lakes.
- New or real shapes: Iberia with the rias, Brittany, Cotentin, Wadden coast, Jutland and the Danish islands, the Norwegian fjord coast with Lofoten, Vesterålen and Senja, Baltic with Gotland, Öland, Saaremaa, Hiiumaa, Åland, Rügen, Bornholm, Italy, Greece with Peloponnese, Chalkidiki, Euboea and 20 Aegean and Ionian islands, Turkey, Britain with Hebrides, Orkney, Shetland, Ireland, Iceland, Faroe, Greenland (190 points), the Canadian Arctic (21 islands), Svalbard, Novaya Zemlya, Franz Josef Land, Severnaya Zemlya, New Siberian Islands, Taymyr, Kamchatka, Sakhalin, Kurils, Japan, Korea, Philippines (15 islands), Indonesia (40 islands), New Guinea and Melanesia, Gulf of California, Florida, Caribbean (21 islands), Patagonia with Tierra del Fuego and Chiloé, Red Sea, Persian Gulf, Antarctica with peninsula and ice shelves, Balearics, Canaries, Madeira, Azores, Cape Verde, Hawaii, Galápagos.
- Lakes redrawn: Caspian with Kara-Bogaz-Gol, Great Lakes (Michigan and Huron one water), 12 more in North America, African rift lakes, Baikal, Balkhash, Ladoga, Onega, Peipus, Vänern, Vättern, IJsselmeer and others.
- Elevation grid rebuilt from the same control points plus 26 new ones for added islands and ice shelves (`scripts/cartographer/relief.txt`, last block): 77 cells appeared, 32 vanished, 288 kept cells changed near the new controls.
- Sources: `scripts/cartographer/world/*.txt` (rings by region), `lakes.txt`, `relief.txt`, `points.txt`. Tools: `build.py` (draft, proof, `--write`), `points.py` (fixture), `draw.cjs` (sheets with sharp), `fix.py` (replace a run of points), `run-test.ts` (scenarios without the runner).
- Repository test `S/🧪️tests/🗺️world/` (`🥒️.feature`, `🟦️.ts`, `🐍️.py`), fixture `S/🧫️fixtures/🗺️world/🔣️.json`, oracle entry `shapely-staffage-world-outline` in `S/🔮️oracles/🔣️.json`.

## Proof
- shapely: 0 invalid rings, 0 pairs of rings that meet (land and lakes), 0 lakes leaving land, 0 points off the sheet or with more than two decimals.
- **311 of 311 stations strictly on land** (before: within 0.3°). Coasts were pushed out by up to 0.1° at about 40 coastal airports and small islands (Malé, Mahé, Malta, Tahiti, Upolu, Santa Cruz, Praia, Ponta Delgada among them).
- **478 known points right of 478**: 283 land (towns, capes, peninsulas, islands), 195 sea (seas, straits, gulfs, bays) on all coasts; the old check had 60 sea points.
- Test scenarios `known-points`, `stations-on-land`, `rings`: the Python oracle passes; the TypeScript subjects pass through `scripts/cartographer/run-test.ts` with projections identical to the oracle (rings check 1.7 s).
- `scripts/climate-data/check.py` on the new file: schema 0 errors, elevation against 53 stations median 116 m and against 63 plateaus and basins median 60 m, both unchanged.
- Sheets in `🗑️generated/cartographer/`: world, europe, east-asia, north-america, arctic, and mediterranean, north-europe, south-east-asia, south-america, africa, siberia, south-asia, oceania, caribbean, antarctic.

## Open
- **`repo test-file` did not run the feature**: it waited 15 minutes for 512 MB and ended `not-run` (capacity, blocker `g1-m03-595`). The runner has therefore not yet executed the three scenarios.
- I looked closely at world, europe, north-europe, mediterranean, east-asia, north-america, arctic, south-east-asia, south-america, siberia and africa. South Asia, Oceania, Caribbean and Antarctica I judged on the world sheet only.
- The known points and the outline come from the same memory; the test guards against regressions and gross errors, it is not a survey comparison. Expect 0.1° to 0.3° error on most coasts, more in Siberia, the Canadian Arctic and Antarctica.
- Still schematic: Novaya Zemlya (too straight), Baffin Island's south, Cenderawasih Bay (too small), West Africa (smooth), Dalmatia (only Cres and Hvar), Chilean channels (zigzag only), Yangtze mouth (spiky).
- `scripts/climate-data/build_world.py` still writes the old outline to the same catalog file; do not run it, `scripts/cartographer/build.py --write` replaces it.
- Antarctic coast cells keep the high values of the earlier relief (1000 to 2200 m at the ice edge) except on the Ronne and Ross shelves.
