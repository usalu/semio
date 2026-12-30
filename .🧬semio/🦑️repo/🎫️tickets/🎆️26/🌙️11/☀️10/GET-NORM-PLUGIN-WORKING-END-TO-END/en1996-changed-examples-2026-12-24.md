# EN 1996: examples whose verdict or governing row changes (24 December 2026)

Before = the state delivered to the web site, after = the live folder now, for the same document. Both columns were calculated with the real Rust checks, compiled alone; the independent Python oracle has the same new values. "No resistance left" means a reduction factor of 0. All registry rows are unverified, so no example shows a pass.

## The standard example is changed

Its floor had only 120 mm of bearing on a wall of 365 mm. The German annex allows a planned eccentricity of t/3 (NCI 7.2, NA.7); the load stands 0.39 t off the axis. That document now fails (117 %) and is kept as `shallow-bearing-fail`.

The new bearing is 240 mm; 125 mm stay for an edge unit with insulation. The simplified method applies again (at least 0.45 t = 164 mm). Changed by hand: `compliant_clay_wall`, the text and JSON of the showcase, the demo document, the default document of the scene, `detail-chase-warning` and the four `-pass` documents. In the showcase the 300 mm wall `wall-slender-ok` has 300 mm of bearing: with 120 mm it fails in compression under the least vertical force with wind and earth pressure (20 % → 338 %).

**To do in a build:** the binary file of the example (`🖼️assets/🧱️loadbearing-wall/…/🎒️.pack.semio`) still holds 120 mm. It is compressed and needs the shared regeneration.

| Standard example (`loadbearing-wall`) | Old document, delivered | Old document, now | New document, now |
|---|---|---|---|
| Planned eccentricity 7.2 | no row | **117 %, fails** | 68 % |
| Compression 6.1.2 | 32 % | 37 % | 8 % |
| Bending 6.3 | 26 % | 34 % | 25 % |
| Simplified method | 5 % | does not apply | 9 % |
| Governing row | bed joint 80 % | planned eccentricity 117 % | bed joint 80 % |

## Verdict

- shallow-bearing-fail: no failing row → failing

## Changes per example

### example basement

Verdict: failing → failing

- now fails: `6.1.2.compression.mid.wall-basement.uls-earth` 8 % → no resistance left
- now fails: `6.1.2.compression.wall-basement.uls-earth` 31 % → no resistance left
- now fails: `7.2.eccentricity.wall-basement.uls-earth` new row, 127 %
- governing row: `6.2.shear.wall-basement.uls-earth` 172 % → `m-16.n-mid-wind.wall-basement.uls-earth.wind` no resistance left

### example multi-fail

Verdict: failing → failing

- now fails: `6.2.shear.wall-weak.uls-bad` 23 % → 1159 %
- now fails: `7.2.eccentricity.wall-weak.uls-bad` new row, 200 %
- governing row: `m-81.n-rd.wall-weak.simplified-vertical` no resistance left → `m-90.mu-fi.wall-weak.tabulated-fire` no resistance left

### detail-chase-warning

Verdict: no failing row → no failing row (with the new bearing)

- governing row: `8.6.chase-distance.chase-2` 225 % → `8.6.chase-depth.chase-3` no resistance left (a horizontal chase at mid-height needs a calculation)

### detail-extent-fail

Verdict: failing → failing

- now fails: `1-2.fire.load.wall-b` 58 % → no resistance left
- now fails: `6.2.shear.wall-b.uls-snow` 57 % → 119 %
- now fails: `7.2.eccentricity.wall-a.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-a.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-b.uls-snow` new row, 303 %
- now fails: `7.2.eccentricity.wall-b.ulsinz` new row, 171 %
- governing row: `m-81.n-rd.wall-b.simplified-vertical` no resistance left → `m-90.mu-fi.wall-b.tabulated-fire` no resistance left

### detail-rich-fail

Verdict: failing → failing

- now fails: `7.2.eccentricity.wall-a.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-a.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-b.uls-snow` new row, 159 %
- now fails: `7.2.eccentricity.wall-b.ulsinz` new row, 136 %
- governing row: `6.1.2.compression.wall-b.ulsinz` no resistance left → `m-16.n-mid-wind.wall-b.uls-snow.wind` no resistance left

### entered-geometry-fail

Verdict: failing → failing

- now fails: `6.1.2.compression.mid.wall-slender-ok.uls-snow` 20 % → 338 %
- now fails: `6.1.2.compression.wall-slender-ok.uls-snow` 53 % → 338 %
- now fails: `7.2.eccentricity.wall-a.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-a.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-b.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-b.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-concentrated.seismic` new row, 117 %
- now fails: `7.2.eccentricity.wall-concentrated.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-concentrated.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-confined.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-confined.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-slender-ok.uls-snow` new row, 110 %
- now fails: `7.2.eccentricity.wall-slender-ok.ulsinz` new row, 110 %
- governing row: `input.unitWidthM.wall-b` 100 % → `6.1.2.compression.wall-slender-ok.uls-snow` 338 %

### fire-beyond-table

Verdict: failing → failing

- now fails: `1-2.fire.load.wall-thin` 13 % → 530723 %
- now fails: `6.2.shear.wall-thin.uls-snow` 54 % → 126 %
- now fails: `7.2.eccentricity.wall-thin.uls-snow` new row, 148 %
- governing row: `6.3.flexure.wall-thin.uls-snow` 355 % → `m-16.n-mid-wind.wall-thin.uls-snow.wind` no resistance left

### forgotten-entries-fail

Verdict: failing → failing

- now fails: `1-2.fire.load.wall-slender` 8 % → no resistance left
- now fails: `7.2.eccentricity.wall-shear.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-shear.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-slender.uls-snow` new row, 1018 %
- now fails: `7.2.eccentricity.wall-slender.ulsinz` new row, 133 %
- now fails: `m-44.compression.wall-slender.prestress.tendon-1` 10 % → no resistance left
- governing row: `6.1.2.compression.wall-slender.ulsinz` no resistance left → `m-90.mu-fi.wall-slender.tabulated-fire` no resistance left

### masonry-design-effects

Verdict: failing → failing

- now fails: `1-2.fire.load.wall-overloaded` 76 % → 103 %
- now fails: `7.2.eccentricity.wall-braced.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-seismic.seismic` new row, 117 %

### masonry-rich-fail

Verdict: failing → failing

- now fails: `1-2.fire.load.wall-slender` 27 % → no resistance left
- now fails: `6.3.flexure.wall-slender.ulsinz` 18 % → no resistance left
- now fails: `7.2.eccentricity.wall-slender.uls-snow` new row, 445 %
- now fails: `7.2.eccentricity.wall-slender.ulsinz` new row, 133 %
- governing row: `6.1.2.compression.wall-slender.ulsinz` no resistance left → `m-90.mu-fi.wall-slender.tabulated-fire` no resistance left

### masonry-showcase-fail

Verdict: failing → failing

- now fails: `1-2.fire.load.wall-b` 18 % → no resistance left
- now fails: `1-2.fire.load.wall-slender-ok` 13 % → 3927 %
- now fails: `5.5.1.slenderness.wall-b` 64 % → 147 %
- now fails: `6.1.2.compression.mid.wall-slender-ok.uls-snow` 59 % → no resistance left
- now fails: `6.1.2.compression.mid.wall-slender-ok.ulsinz` 54 % → 190 %
- now fails: `6.1.2.compression.wall-slender-ok.uls-snow` 59 % → no resistance left
- now fails: `6.1.2.compression.wall-slender-ok.ulsinz` 54 % → 190 %
- now fails: `6.2.shear.wall-b.uls-snow` 57 % → 134 %
- now fails: `6.2.shear.wall-slender-ok.uls-snow` 50 % → 128 %
- now fails: `7.2.eccentricity.wall-a.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-a.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-b.uls-snow` new row, 303 %
- now fails: `7.2.eccentricity.wall-b.ulsinz` new row, 171 %
- now fails: `7.2.eccentricity.wall-concentrated.seismic` new row, 117 %
- now fails: `7.2.eccentricity.wall-concentrated.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-concentrated.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-confined.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-confined.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-slender-ok.uls-snow` new row, 124 %
- governing row: `m-51.anchor.wall-confined.ties.tie-2.anchor` no resistance left → `m-90.mu-fi.wall-b.tabulated-fire` no resistance left

### negative-entries-fail

Verdict: failing → failing

- now fails: `6.1.2.compression.mid.wall-slender-ok.uls-snow` 20 % → 338 %
- now fails: `6.1.2.compression.wall-slender-ok.uls-snow` 53 % → 338 %
- now fails: `7.2.eccentricity.wall-b.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-b.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-slender-ok.uls-snow` new row, 110 %
- now fails: `7.2.eccentricity.wall-slender-ok.ulsinz` new row, 110 %
- governing row: `input.supportSides.wall-a` 100 % → `6.1.2.compression.wall-slender-ok.uls-snow` 338 %

### reinforced-depth

Verdict: failing → failing

- now fails: `1-2.fire.load.wall-thin-bars` 15 % → no resistance left
- now fails: `1-2.fire.load.wall-thin-open` 15 % → no resistance left
- now fails: `5.5.1.slenderness.wall-thin-bars` 64 % → 147 %
- now fails: `5.5.1.slenderness.wall-thin-open` 64 % → 147 %
- now fails: `6.2.shear.wall-thin-bars.uls-snow` 57 % → 119 %
- now fails: `6.2.shear.wall-thin-open.uls-snow` 57 % → 119 %
- now fails: `7.2.eccentricity.wall-a.uls-snow` new row, 117 %
- now fails: `7.2.eccentricity.wall-a.ulsinz` new row, 117 %
- now fails: `7.2.eccentricity.wall-thin-bars.uls-snow` new row, 303 %
- now fails: `7.2.eccentricity.wall-thin-bars.ulsinz` new row, 171 %
- now fails: `7.2.eccentricity.wall-thin-open.uls-snow` new row, 303 %
- now fails: `7.2.eccentricity.wall-thin-open.ulsinz` new row, 171 %
- governing row: `m-16.n-mid-wind.wall-thin-open.uls-snow.wind` no resistance left → `m-90.mu-fi.wall-thin-open.tabulated-fire` no resistance left

### shallow-bearing-fail

Verdict: no failing row → failing

- now fails: `7.2.eccentricity.wall-shallow.ulsinz` new row, 117 %
- governing row: `m-70.bed-joint.wall-shallow` 80 % → `7.2.eccentricity.wall-shallow.ulsinz` 117 %

### sqlite-example

Verdict: failing → failing

- now fails: `1-2.fire.load.duplicate wall 世界` 13 % → no resistance left
- now fails: `6.1.2.compression.mid.duplicate wall 世界.case 世界` 64 % → no resistance left
- now fails: `m-34.n-max.duplicate wall 世界.soil` 37 % → 112 %

## No change of verdict or governing row

| Example | Governing row | Before | After |
|---|---|---|---|
| example loadbearing-wall | `m-70.bed-joint.wall-north` | 80 % | 80 % |
| example members | `m-50.density.wall-members.ties.tie-1.cavity` | 6875 % | 6875 % |
| example concentrated-load | `m-70.bed-joint.wall-concentrated` | 80 % | 80 % |
| example reinforced | `m-40.as-min.wall-reinforced` | 82 % | 82 % |
| example bracing | `6.2.shear.wall-shear-a.ulsinz` | 152 % | 208 % |
| example opening | `m-70.bed-joint.wall-openings` | 80 % | 80 % |
| detail-rich-pass | `3.1.material.wall-b` | 80 % | 80 % |
| masonry-combination-patterns | `6.1.3.concentrated.uplift.lc.beam` | no resistance left | no resistance left |
| masonry-rich-pass | `m-70.bed-joint.wall-concentrated` | 80 % | 80 % |
| masonry-seismic-pass | `m-70.bed-joint.wall-concentrated` | 80 % | 80 % |
| masonry-showcase-pass | `m-43.col-spacing.wall-confined.confined.conf-1` | 88 % | 88 % |
| no-load-case | `m-50.density.partition-zero.ties.tie-1.cavity` | 1500 % | 1500 % |
| showcase | `m-43.col-spacing.wall-confined.confined.conf-1` | 88 % | 88 % |
| scene default | `8.6.chase-distance.chase-1` | no resistance left | no resistance left |

## Characteristic strength f_k in the examples

181 walls of the stored documents and mutation fixtures compared.

| Document | Wall | f_k before [MPa] | after [MPa] |
|---|---|---|---|
| sqlite-example | duplicate wall 世界 | 7.483 | 5.061 |
| ↕️change-wall-thickness/✅apply/🔣️.after.json | wall-north | 6.532 | 5.225 |
| 🧈change-mortar-type/✅apply/🔣️.after.json | wall-north | 7.483 | 4.926 |
| 🧱change-unit-width/✅apply/🔣️.after.json | wall-north | 6.532 | 5.225 |
| 🧷️change-wall-web-spacing-m/✅apply/🔣️.after.json | duplicate wall 世界 | 3.849 | 3.095 |
| 🧷️change-wall-web-spacing-m/✅apply/🔣️.before.json | duplicate wall 世界 | 3.849 | 3.095 |

## Where the K formula gave more than the tables NA.4 to NA.11

Tried for f_st = 5, 10, 20 and 35 N/mm². The German annex now takes the table value here; the last three columns show the worst f_st. Without a table (concrete units in thin layer mortar, aerated units in other mortar) the formula stays.

| Unit | Group | Mortar | f_m | f_st with too much | worst f_st | formula f_k | table f_k | too much by |
|---|---|---|---|---|---|---|---|---|
| clay | 2 | gp | 5 | 35 | 35 | 7.54 | 6.74 | 12 % |
| clay | 3 | gp | 5 | 20, 35 | 35 | 6.79 | 3.99 | 70 % |
| clay | 3 | gp | 10 | 10, 20, 35 | 35 | 8.07 | 4.46 | 81 % |
| clay | 4 | gp | 5 | 20, 35 | 35 | 6.03 | 3.99 | 51 % |
| clay | 4 | gp | 10 | 20, 35 | 35 | 7.17 | 4.46 | 61 % |
| calcium silicate | 2 | gp | 5 | 35 | 35 | 7.54 | 6.74 | 12 % |
| calcium silicate | 3 | gp | 5 | 35 | 35 | 7.54 | 6.74 | 12 % |
| calcium silicate | 4 | gp | 5 | 35 | 35 | 7.54 | 6.74 | 12 % |
| concrete | 1 | gp | 5 | 5, 10, 20, 35 | 35 | 9.05 | 5.00 | 81 % |
| concrete | 1 | gp | 10 | 5, 10, 20, 35 | 35 | 10.76 | 8.39 | 28 % |
| concrete | 2 | gp | 5 | 20, 35 | 35 | 7.54 | 4.79 | 58 % |
| concrete | 2 | gp | 10 | 20, 35 | 35 | 8.97 | 7.94 | 13 % |
| concrete | 3 | gp | 5 | 20, 35 | 35 | 7.54 | 4.79 | 58 % |
| concrete | 3 | gp | 10 | 20, 35 | 35 | 8.97 | 7.94 | 13 % |
| concrete | 4 | gp | 5 | 20, 35 | 35 | 7.54 | 4.79 | 58 % |
| concrete | 4 | gp | 10 | 20, 35 | 35 | 8.97 | 7.94 | 13 % |
| clay | 1 | lw | 5 | 5, 10, 20, 35 | 35 | 9.05 | 3.09 | 192 % |
| clay | 2 | lw | 5 | 5, 10, 20, 35 | 35 | 7.54 | 3.09 | 144 % |
| clay | 3 | lw | 5 | 5, 10, 20, 35 | 35 | 6.79 | 3.09 | 119 % |
| clay | 4 | lw | 5 | 5, 10, 20, 35 | 35 | 6.03 | 3.09 | 95 % |
| calcium silicate | 1 | lw | 5 | 5, 10, 20, 35 | 35 | 9.05 | 3.09 | 192 % |
| calcium silicate | 2 | lw | 5 | 5, 10, 20, 35 | 35 | 7.54 | 3.09 | 144 % |
| calcium silicate | 3 | lw | 5 | 5, 10, 20, 35 | 35 | 7.54 | 3.09 | 144 % |
| calcium silicate | 4 | lw | 5 | 5, 10, 20, 35 | 35 | 7.54 | 3.09 | 144 % |
| concrete | 1 | lw | 5 | 5, 10, 20, 35 | 35 | 9.05 | 3.61 | 151 % |
| concrete | 2 | lw | 5 | 20, 35 | 35 | 7.54 | 3.61 | 109 % |
| concrete | 3 | lw | 5 | 20, 35 | 35 | 7.54 | 3.61 | 109 % |
| concrete | 4 | lw | 5 | 20, 35 | 35 | 7.54 | 3.61 | 109 % |
| clay | 1 | tl | 10 | 5, 10, 20, 35 | 35 | 14.37 | 6.28 | 129 % |
| clay | 2 | tl | 10 | 5, 10, 20, 35 | 35 | 14.37 | 6.28 | 129 % |
| clay | 3 | tl | 10 | 5, 10, 20, 35 | 35 | 14.37 | 6.28 | 129 % |
| clay | 4 | tl | 10 | 5, 10, 20, 35 | 35 | 14.37 | 6.28 | 129 % |
| calcium silicate | 1 | tl | 10 | 20, 35 | 35 | 14.37 | 13.75 | 5 % |
| calcium silicate | 2 | tl | 10 | 10, 20, 35 | 35 | 14.37 | 7.56 | 90 % |
| calcium silicate | 3 | tl | 10 | 10, 20, 35 | 35 | 14.37 | 7.56 | 90 % |
| calcium silicate | 4 | tl | 10 | 10, 20, 35 | 35 | 14.37 | 7.56 | 90 % |
| aerated | 1 | tl | 10 | 5 | 5 | 2.75 | 2.60 | 6 % |
| aerated | 2 | tl | 10 | 5 | 5 | 2.75 | 2.60 | 6 % |
| aerated | 3 | tl | 10 | 5 | 5 | 2.75 | 2.60 | 6 % |
| aerated | 4 | tl | 10 | 5 | 5 | 2.75 | 2.60 | 6 % |
