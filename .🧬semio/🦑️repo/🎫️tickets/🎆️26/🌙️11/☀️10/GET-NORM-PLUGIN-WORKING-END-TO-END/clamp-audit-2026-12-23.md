# Range limits that can panic (`clamp` with min > max or NaN), 23 December

Audit by a read-only agent; the classification is not independently verified. Trigger: EN 1994's first small run crashed after an edit.

**Rule for the fixes**
1. A value that makes no sense (length, thickness, depth, span <= 0, NaN) is an input error of the document: schema lower bound for new entries, and a row that names the field. It never reaches a formula.
2. An empty allowed range (min > max) is a result: the row is open or fails with this reason. Never swap or widen the bounds silently.
3. Scene and diagrams never crash on a refused document: they draw nothing for the element or use an ordered range.
4. One test per fixed place with the concrete input, and one edit test per norm that sets every length to 0, a negative and a very large value and evaluates and renders.

## Clamp audit: EN 1995, 1996, 1999 and the other norms (read-only)

**Bottom line:** 13 sites can panic from a concrete document value, 34 are unclear, and 120 are safe. The panics are all in scene/diagram/handle builders, not in the norm checks themselves. I did not confirm whether those builders run on every evaluation, so the "evaluation crash" may come from one of them or from a site I could not classify.

**Counts:** 199 sites in the list. Minus 28 in EN 1994 and 4 ignored, that leaves 167 classified as 120 SAFE + 13 CAN PANIC + 34 UNCLEAR.

**Ignored (4):** `handle-drag-tool/🦀️.rs:182` (`l.clamp`), `snap/🦀️.rs:56` (`limits.clamp`), `typed-entry/🦀️.rs:44` (`limits.clamp`), `structural-scene/…/handles/🦀️.rs:176` (`let clamp = |v| …`).

**Method notes:**
- `clamp` panics only if min > max or a bound is NaN. A NaN *value* passes through.
- Schema bounds: I checked the snapshot readers (`normWireRange`). Where a lower bound is read on load (en1996 `lengthM`/`heightM`/`thicknessM`, en1991 `bridgeSpan`, en1993 `length`, en1997 `height`, en1995 `hM`/`notchDepthM`), I count the site as SAFE and note it. Mutation/edit paths were only partly checked (en1996: 100 of 147 mutation readers use `normWireRange`).
- Constant pairs named MIN/MAX are counted as SAFE. I did not read every constant value.
- Scratch: I wrote a temporary copy of the list to the scratchpad (`/private/tmp/claude-501/s/630522798485/scratchpad/nonen.txt`) and deleted it. Nothing else was written. No git or build commands were run.

Path prefixes used below: `🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/` (EN 1995), and the same pattern for the other norms.

### EN 1995 (9 sites: 4 SAFE, 5 CAN PANIC)

| Site (under prefix) | Bounds | Concrete input | Fix |
|---|---|---|---|
| `🎬️scene/🧱️entities/🗂️rows/🦀️.rs:75` | `len*spans` clamped to `h`..`12*spans` | member depth `h` = 12 500 mm (12.5 m); `hM` has no maximum in the schema | `len.max(h).min(12.0*spans)` |
| `🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:121` | `(p.h - p.hef)` clamped to `0..0.7*p.h` | `h` < 0 (e.g. -100 mm); schema forbids it, and the module's own doc says such values reach the checks | `0.7 * p.h.max(0.0)` |
| `🎬️scene/📈️diagrams/🧩️entity-curves/🦀️.rs:148` | `(h - hef)` clamped to `0..0.7*h` | same as above | same as above |
| `🖐️handcrafted/📐️drawings/🦀️.rs:49` | `notch_depth` clamped to `0..h_m*MM` | `h_m` < 0 | `h.max(0.0)` before clamp |
| `🖐️handcrafted/📐️drawings/🦀️.rs:50` | `reach` clamped to `0..span_m*MM` | `span_m` = -4 m; `spanM` has no lower bound in the schema | `length.max(0.0)` |

SAFE (4): `⚙️…/⚖️timber/🧱️entities/🦀️.rs:624` (const 1..12 / 1..6), `…/🪵️members/🦀️.rs:50` (const 2..24), `…/📉️effect-profile/🦀️.rs:157` (const), `…/📈️diagrams/🧩️components/🦀️.rs:38` (const 0.3..1.0).

### EN 1999 (15 sites: 8 SAFE, 7 CAN PANIC)

| Site (under prefix) | Bounds | Concrete input | Fix |
|---|---|---|---|
| `🎬️scene/🔥️fire-and-fatigue/🦀️.rs:37` | `location_x` clamped to `0..pose.length` | member `length` = -2 m. The schema gives `length` no lower bound and the reader is `normWireNumber`; the layout copies `member.length` unchanged (`📍️layout/🦀️.rs:49`) | clamp the pose length once in layout: `length: member.length.max(0.0)` (and `sheet.span`) |
| `🎬️scene/🔥️fire-and-fatigue/🦀️.rs:73` | `load.x` clamped to `0..pose.length` | sheet `span` = -1 m, or member length -2 m | same fix |
| `🎬️scene/🕹️handles/🎚️gauges/🦀️.rs:313` | `location_x` clamped to `0..stand.length` | member length -2 m | same fix |
| `🎬️scene/🕹️handles/🎚️gauges/🦀️.rs:322` | `load.x` clamped to `0..length` | sheet span -1 m | same fix |
| `🎬️scene/🕹️handles/🎚️gauges/🦀️.rs:341` | `run.start` clamped to `0..stand.length` | member length -2 m | same fix |
| `🎬️scene/🕹️handles/🦀️.rs:346` | `location_x` clamped to `0..pose.length` | member length -2 m | same fix |
| `🎬️scene/🕹️handles/🦀️.rs:354` | `load.x` clamped to `0..pose.length` | sheet span -1 m | same fix |

SAFE (8): `🧬️…/🔗️…/🔩️…` sites: `members/🦀️.rs:21` (const 1..12), `…/🪟️patch-resistance/🦀️.rs:37` (const 0.005..0.5), `…/🔩️connection-diagrams/🦀️.rs:179` (const 0.002..0.012), `…/🥫️sheet-diagrams/🦀️.rs:100` (`top_t = max(0.008, 1.5t)`), `…/🕹️handles/🎚️gauges/🦀️.rs:183` (COLUMNS = 12), `…/🔥️fire-diagrams/🦀️.rs:50` (`end_min ≥ 5`), `…/⚖️checks/📏️parts/🔩️alloys-and-sections/🦀️.rs:579` and `:584` (`ndp.en1999.alpha-max` = 1.25 ≥ 1).

### EN 1996 (41 sites: 29 SAFE, 1 CAN PANIC, 11 UNCLEAR)

**CAN PANIC:**
| Site (under prefix) | Bounds | Concrete input | Fix |
|---|---|---|---|
| `🎬️scene/🪚️details/🦀️.rs:129` | `chase.depth_m` clamped to `FACE` (0.006) .. `wall.thickness_m` | wall thickness 0.005 m (5 mm, valid under the schema) with any chase | `.clamp(FACE.min(wall.thickness_m), wall.thickness_m)` |

**UNCLEAR:**
| Site (under prefix) | What I could not determine |
|---|---|
| `🎬️scene/🧮️profile/🦀️.rs:170` | sign of `f_d`; panics if `0.2*f_d` < 0 |
| `🧬️schema/⚖️masonry/🧱️evaluate-wall/🏋️load-case-checks/🦀️.rs:342` | same, `f_d` |
| `🧬️schema/⚖️masonry/🧱️evaluate-wall/🏋️load-case-checks/🦀️.rs:275` | `l` is `effective_length_m(wall)` (not read); panics if below 1 mm; schema allows a 0.5 mm wall length |
| `🎬️scene/🥞️diaphragm/🦀️.rs:23` | panics when the profile has 1 element (`clamp(1, 0)`) |
| `🧬️schema/📇️masonry-catalogue/🌦️serviceability-simplified-and-fire/🦀️.rs:88` | NDP cell pair `lo`/`hi` ordering not checked |
| `🧬️schema/📇️masonry-catalogue/🥞️diaphragm/🦀️.rs:105` | `span` tuple from caller; inverted span panics |
| `🧬️schema/📇️masonry-catalogue/🥞️diaphragm/🦀️.rs:135` | panics when `w` has 1 element |
| `🧬️schema/📇️masonry-catalogue/🪵️shear-and-lateral/🦀️.rs:26` | `l_m` from catalogue input, sign not checked |
| `🧬️schema/📚️masonry-tables/🔬️numerical-models/🦀️.rs:77` | `lo[k]`/`hi[k]` solver bounds, ordering not traced |
| `🧬️schema/📚️masonry-tables/🔬️numerical-models/🦀️.rs:321` | panics if `f_yd` < 0 |
| `🧬️schema/📚️masonry-tables/📚️normative-tables/🦀️.rs:15` | grid assumed ascending |

SAFE (29): 22 rely on schema `exclusiveMinimum` (verified on load), 7 are const or guarded (`.max(0.01)`, `.max(1e-9)`, const 0.02..0.6 etc.).

### EN 1991 (16 sites: 14 SAFE, 2 UNCLEAR)

UNCLEAR: `🧬️schema/💡️inferences/🦀️.rs:450` (`self.value.clamp(self.bounds.0, self.bounds.1)`; bounds not traced) and `🧬️schema/💡️inferences/🌪️wave3-checks/🦀️.rs:269` (`v_min`/`v_max` table ordering not checked).

SAFE (14): the `bridge_span.max(1.0)` guarded sites (`scene/📈️diagrams/🦀️.rs:268`, `scene-members/🌉️traffic/🦀️.rs:119/226/235/246`), `…/🌉️traffic/🦀️.rs:340` (upper bound `max`'d over lower), `…/🕹️handles/🦀️.rs:160`, `…/🚁hazards/🦀️.rs:32`, `…/🫙silo/🦀️.rs:20`, `…/🌀️deflection/🦀️.rs:59`, `…/wave3-checks/🦀️.rs:85` (NaN-safe min/max), and three NDP-bounded sites (`parts/🦀️.rs:391` 0.6 ≤ 1; `:477` cap 4.0 ≥ 0.8; `:1305` 2500 ≤ 5000 Pa).

### EN 1992 (17 sites: 12 SAFE, 5 UNCLEAR)

UNCLEAR:
- `🧬️schema/📸️snapshot/🦀️.rs:1077`: `points[0].0`..`points[n-1].0` ordering; panics if first > last.
- `🧬️schema/💡️inferences/⚖️checks/🌡️fire-field/🦀️.rs:110`: `heat.len()-1` underflows when empty.
- `🧬️schema/💡️inferences/⚖️checks/🌡️fire-field/🦀️.rs:430`: `clamp(0.0, w)`; panics if `w` < 0; `w` not traced.
- `🧬️schema/💡️inferences/⚖️checks/📐️section-resistance/📐️section-geometry/🦀️.rs:231`: `clamp(0.0, depth)`; panics if depth < 0.
- `✏️editor/🦀️.rs:282`: `clamp(1, samples.len())`; panics on empty samples.

SAFE (12): constant bounds or `max`-guarded (crack-pattern:65, fire-field:39/116/143/144/310/311, analysis-models:9, materials:225, shear-torsion:10/224/232).

### EN 1993 (9 sites: 6 SAFE, 3 UNCLEAR)

UNCLEAR:
- `⚖️checks/📏️parts/🦀️.rs:382`: `m_y_v_rd_i(...).clamp(0.0, m_c)`; panics if `m_c` < 0; `m_c` not traced.
- `⚖️checks/🧮️clauses/🔬️stainless/🦀️.rs:72`: `clamp(1.2, 1.2 + 2n)`; panics if `n` < 0. `n_z = N_Ed/(χ·N_Rk/γ)` (`special-parts-checks:329`), so a tension-signed `N_Ed` (e.g. -100 kN) gives `n` < 0. Not traced whether `N_Ed` is made non-negative first.
- `⚖️checks/📇️catalogue/🧮️evaluators/thermal-plate.rs:46`: `clamp(0.0, (count-1) as f64)`; underflows when `count` = 0.

SAFE (6): `design-diagrams/🦀️.rs:402` (bounds from floor/ceil), `joint-rows/🦀️.rs:26` (const 0.01 vs `max(0.05)`), `frame-envelope/🦀️.rs:524`, `clauses/🌐️global/🦀️.rs:108`, `clauses/🌀️warping-torsion/🦀️.rs:73` (schema `length` exclusiveMinimum), `clauses/🏷️classification/🦀️.rs:54`.

### EN 1997 (12 sites: 10 SAFE, 2 UNCLEAR)

UNCLEAR:
- `⚖️checks/📇️catalogue/⛰️slopes/🦀️.rs:63`: `clamp(0.0, k.h)`; panics if the slice height `k.h` < 0; not traced.
- `⚖️checks/🔭️investigation-extent/🦀️.rs:192`: `cpt_nkt.clamp(lo, hi)`; the source of `lo`/`hi` not traced.

SAFE (10): `ground-derivation/🦀️.rs:68`, `:145`, `geotechnical-parts/🦀️.rs:386`, `station-fields/🦀️.rs:76`, `catalogue/🌊️seepage/🦀️.rs:30`, `:31`, `entity-catalogue-cases/🦀️.rs:21` and `:27` (schema `height` exclusiveMinimum), `pile-wall-slope-and-uplift-checks/🦀️.rs:219`, `lateral-and-seismic-checks/🦀️.rs:143`.

### EN 1990 (12 sites: 10 SAFE, 2 UNCLEAR)

UNCLEAR:
- `⚖️checks/…/working-life-and-bridge-annexes/🦀️.rs:43`: `years.clamp(lo, hi)`; `lo`/`hi` from the annex table, not traced. **Cleared 23 December: ordered, cannot panic; test added.**
- `🎬️scene/📉️envelope-and-targets/🦀️.rs:183`: `reference_period_years.clamp(PERIODS[0], PERIODS[last])`; ordering of `PERIODS` not read. **Cleared 23 December: ordered, cannot panic; test added.**

SAFE (10): constant or guarded bounds (`members/🦀️.rs:19`, `envelope-and-targets/🦀️.rs:190/201`, `ranking-and-reliability/🦀️.rs:78/93`, `diagrams/🦀️.rs:252/415`, `rail-dynamics/🦀️.rs:155`, `reliability-math/🦀️.rs:173`, `factor-overrides/🦀️.rs:234`).

### EN 1998 (9 sites: 9 SAFE)

All constant or guarded: `geotechnical/🦀️.rs:49`, `:103`, `:148` (`clip`, const 0..4/0..1), `horizontal-elements/🦀️.rs:218` (0..4), `diagrams/🦀️.rs:140` and `:165` (0..4), `buildings/🦀️.rs:196` (`total.max(0.1)`), `capacity/🦀️.rs:280` (1..1.6), `bridge-action-views/🦀️.rs:131` (0.02..4).

### Other norms and folders

| Area | SAFE | CAN PANIC | UNCLEAR |
|---|---|---|---|
| `🎬️structural-scene` (9) | 7 | 0 | 2: `🧮️tessellation/🦀️.rs:119` (`turn.clamp(lo, hi)`, lod bounds not traced); `🧬️schema/📈️diagram2d/🦀️.rs:169` (method `clamp` calls `value.clamp(self.min, self.max)`; axis min/max not traced) |
| `🏭️vdi3805` (4) | 4 | 0 | 0 |
| `🧱️din4108` (2) | 2 | 0 | 0 |
| `🌬️din16798` (2) | 2 | 0 | 0 |
| `⚡️din18599` (1) | 1 | 0 | 0 |
| `📇️registry` (5) | 2 | 0 | 3 (below) |
| `🧮️mechanics` (3) | 0 | 0 | 3 (below) |
| `⚖️compliance` (1) | 0 | 0 | 1 (below) |

**Registry UNCLEAR:**
- `📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧊️viewport3d/⏯️playback/🦀️.rs:74`: `(track.min + steps*step).clamp(track.min, track.max)`. Panics if a document track has min > max; admission check not traced.
- `…/🧊️viewport3d/⏯️playback/🦀️.rs:84`: `to.clamp(track.min, track.max)`, same trigger.
- `…/📐️layout/🦀️.rs:52`: `value.clamp(lo, hi)`; `lo`/`hi` from callers not traced.
- SAFE: `…/✅️checks/📶️utilisation-bar/🦀️.rs:112` (`0..UTILISATION_SCALE_MAX`) and `…/👆️gestures/🦀️.rs:42` (`ZOOM_RANGE`). The constants were not read.

**Mechanics UNCLEAR:**
- `🧮️mechanics/🔲️section/🧵️fibre/🦀️.rs:41`: `clamp(-fy, fy)`. Panics if `yield_stress` < 0 (e.g. -235); not traced.
- `🧮️mechanics/📈️moment-line/🦀️.rs:141`: `x.clamp(0, self.length())`. Panics if span sum is negative; span sign not traced.
- `🧮️mechanics/🌍️geotechnics/🧱️earth-pressure/🦀️.rs:116`: `water.height_m.clamp(0.0, h)`. Panics if wall height `h` < 0 (e.g. -2 m).

**Compliance UNCLEAR:** `⚖️compliance/📜️annex-and-tables/🦀️.rs:177`: `x.clamp(axis[0].1, axis[last].1)`. Panics if the axis is descending or empty; axis order not traced.

### Totals

| | Count |
|---|---|
| EN 1995 | 9 |
| EN 1999 | 15 |
| EN 1996 | 41 |
| EN 1998 | 9 |
| EN 1991 | 16 |
| EN 1992 | 17 |
| EN 1993 | 9 |
| EN 1997 | 12 |
| EN 1990 | 12 |
| Structural-scene, vdi3805, din4108, din16798, din18599 | 9 + 4 + 2 + 2 + 1 = 18 |
| Registry, mechanics, compliance | 5 + 3 + 1 = 9 |
| **Total classified** | **167** |
| Ignored | 4 |
| EN 1994 (excluded) | 28 |
| **List total** | **199** |

Per class: **SAFE 120**, **CAN PANIC 13**, **UNCLEAR 34**.

The 120 SAFE include 24 that rely on schema lower bounds read on load (en1996 22, en1993 `warping-torsion` 1, en1997 `entity-catalogue-cases:27` 1). Those are only as strong as the reader and the mutation path, and the mutation path is only partly verified.

**Strongest lead:** the EN 1999 schema gives member and sheet `length`/`span` no lower bound, and the layout copies them straight into pose lengths. Fixing the layout once covers all 7 EN 1999 panics.