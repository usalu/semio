# EnergyPlus projection vertices

The focused managed run `20261230T070323756Z-18500-ayebzk` used the pinned local EnergyPlus `25.2.0-cf7368216c` and Denver EPW SHA-256 `1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f`. `shading-energyplus-vertices.py` derives its reference from the independently authored generated ventilation cube (input SHA-256 `65ef6da21f7d75b0f92e922c5efe6ece794f34269d3d201fefdfc9bf7f120b96`), scales the enclosure to 6 m, removes ventilation, adds two rectangular windows and runs the same one-day weather period. It does not copy a checked-in model. Both simulations completed with zero warnings and zero severe errors.

The south overhang window is 2 m wide and 3 m high. The east fin window is 3 m wide and 2 m high. Each desired shade depth is 1 m; the comparison models the old stored-height denominator of 2 m and the corrected measured dimension of 3 m. `Output:Surfaces:List,DetailsWithVertices` reports the generated physical shade polygons. The test reads the exact EIO rows, asserts both underlying window extents and all three shade polygons, and measures depth from their vertices (tolerance 0.0051 m for the two-decimal EIO display).

| Fraction supplied | Overhang depth from EIO | Left fin depth | Right fin depth |
| --- | ---: | ---: | ---: |
| Current scalar: 1 / 2 | 1.50 m | 1.50 m | 1.50 m |
| Corrected geometry: 1 / 3 | 1.00 m | 1.00 m | 1.00 m |

For example, the current overhang spans `y=-1.50..0` and the corrected overhang `y=-1.00..0`, at `z=4`; the current left fin spans `x=6..7.50` and corrected `x=6..7.00`, at `y=1`. The right fin has the same respective x extents at `y=4`. The run's generated evidence is under `🗑️generated/shading-vertices-jd52ora5`; input hashes are `b966e93429fe491835ecbc9fba9b8b4cf1e1b9e48fb92a84944e0b1ffa0ec544` (current) and `a2371fa97044929390e2c4a2489fbd4e377ff2d6b08df3d6c160202eaee3f42b` (corrected), and EIO hashes are `75d16edcf1e7b0a3395f32b006a4013c7dc20b4f587240f8b7312e9dd3eb71d5` and `f749878b9e33b4ff6fc62a2c4ac7ba0ec32f4f43974662bbf4174d3e0f77860d` respectively.

This establishes actual EnergyPlus geometry for the two authored projection inputs; it does not execute the BEM codec, test its Rust types, establish thermal equivalence, or cover nonrectangular and tilted shapes. The detached combined native stage and its remaining compiler requirement are recorded in `shading-area-combined-stage.md`.

## Reproducible reference and skewed aperture area

The runner now accepts the pinned executable and exact weather file, generates an authenticated fresh cube with [the ventilation oracle](ventilation-runtime-oracle.py), then runs the geometry cases from those exact bytes. It can regenerate its inputs after the ticket's generated outputs are cleared.

Run `20261230T072104092Z-62525-d62tq0` repeated both rectangular projection measurements and measured an independently positioned copy of the skewed aperture's YZ ring on the reference East Wall. The pinned engine's EIO gross surface area is **4.00 m²**. The prior adjacent-side product is approximately 6.7082 m². Its input SHA-256 is `5381bc2673bf61ef176f49983c7478e381a73b5c0e1662a8cf08014d7736aadd`. All one-day geometry runs completed with zero warnings and severe errors. This validates the geometric witness for the mounted aperture-area calculation. Native BEM execution and shaded nonrectangular cases still need their own checks.
