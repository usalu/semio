# Oversized cases

Generate each file in the scratchpad when testing; none is committed. Each must be refused with a message in the UI language, leave the document unchanged and not freeze the window.

| Case | Limit | Make it |
|---|---|---|
| `big.geojson` for map and terrain | 256 KiB per file | `python3 -c 'import json;print(json.dumps({"type":"FeatureCollection","features":[{"type":"Feature","properties":{"name":"x"*300000},"geometry":{"type":"Point","coordinates":[8,46]}}]}))'` |
| `many.csv` for map | 1 000 features per import | `python3 -c 'print("lat,lon");[print(f"{46+i/10000},8") for i in range(1001)]'` |
| `deep.gpx` for map | 64 nested elements | `python3 -c 'print("<gpx>"+"<a>"*70+"</a>"*70+"</gpx>")'` |
| `long-record.geojson` for terrain | 8 KiB per feature record | a LineString of 1 000 positions: `python3 -c 'import json;print(json.dumps({"type":"FeatureCollection","features":[{"type":"Feature","properties":{},"geometry":{"type":"LineString","coordinates":[[8+i/100000,46] for i in range(1000)]}}]}))'` |
| `side130.asc` for terrain | 129 samples per side | `python3 -c 'print("ncols 130\nnrows 130\nxllcorner 8\nyllcorner 46\ncellsize 0.001");[print(" ".join(["1"]*130)) for _ in range(130)]'` |
| `side129.asc` for terrain (must **succeed**) | at the limit | the same with 129 |
| `big.asc` for terrain | 256 KiB | a valid 129 × 129 grid with `123456.789` in every cell |
