# 📝️ Staffage Assets: Volleyball, Beach Volleyball, Volleyball Net System

Three handcrafted `semio.staffage/v2` assets in `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/`, each with all four scales (1:50, 1:100, 1:200, 1:500) authored in `representations` and in `volumes`, and one manifest row each in `🗂️catalog/🔣️.json`.

| Asset | File | Size | Mass | Poses | Clips |
|---|---|---|---|---|---|
| `volleyball` | `🪑️objects/volleyball/🔣️.json` | Ø 0.210 m (circumference 0.660 m) | 0.270 kg | `resting`, `in-flight`, `spike-contact`, `floor-bounce` | `spin-topspin`, `spin-float`, `squash-contact`, `bounce` |
| `beach-volleyball` | `🪑️objects/beach-volleyball/🔣️.json` | Ø 0.2132 m (circumference 0.670 m) | 0.270 kg | same four | same four plus `wind-drift` |
| `volleyball-net-system` | `🪑️objects/volleyball-net-system/🔣️.json` | 3.23 m high, 11.17 m along the net, 0.17 m across | 79.29 kg | `men-2-43`, `women-2-24`, `ball-in-net`, `wind-bellied` (key pose `net-recoil`) | `ball-into-net`, `wind-ripple`, `lower-to-women` |

World frame of every asset: x ahead, y up, z to the left; ground at y = 0. Lengths in metres, angles in degrees, times in seconds.

## 1. `volleyball` and `beach-volleyball`

### Physical data

| | `volleyball` | `beach-volleyball` | Source |
|---|---|---|---|
| Radius | 0.105 m | 0.1066 m | FIVB Rule 3 (65–67 cm, beach 66–68 cm), literature |
| Mass | 0.270 kg | 0.270 kg | FIVB Rule 3 (260–280 g), literature |
| Pressure (text only) | 0.30–0.325 kg/cm² | 0.175–0.225 kg/cm² | FIVB Rule 3 |
| Panels | 8 swirl panels, 4 yellow and 4 blue, typified as gores twisting 35° each way between two poles | 18 stitched strips: 6 cube faces of 3 strips of 30°, middle strips blue, outer strips yellow | catalogue-typical, authored |
| Cover | dimpled micro-fibre composite 1.3 mm on a 0.7 mm butyl bladder | synthetic leather 1.3 mm on a 0.7 mm butyl bladder | authored estimate |
| Tones (grey 0..1) | yellow 0.88, blue 0.42 | yellow 0.90, blue 0.40 | authored |
| Solar absorptivity | yellow 0.40, blue 0.78 | same | authored estimate |
| Rebound from a 1 m drop | 0.63 m (restitution 0.79), 12 ms contact | 0.12 m on dry sand, 30 ms contact | authored estimate |
| Spike | 27 m/s, 10 ms, mean 729 N, squash 24 mm | 22 m/s, 12 ms, mean 495 N, squash 30 mm | authored estimate (Kao 1994 for speeds) |
| Topspin rate of the loop | 5 rev/s (0.2 s per turn) | 4 rev/s (0.25 s per turn) | authored estimate |
| Reference environment | `office-neutral` (hall, 22 °C, no sun) | `summer-hot-sun` (32 °C, 850 W/m², sand 50 °C) | catalog presets |

### Rig (`mechanical`, root `floor`)

Chain: `floor` → `travel` → `lift` → `side-turn` → `side` → `axis` → `spin` → `press`, plus one fixed bone per panel under `spin`.

| Bone | Joint | Meaning |
|---|---|---|
| `floor` | fixed | floor or sand under the ball (root, origin on the ground under the resting ball) |
| `travel` | prismatic, axis 0°, −30..30 m | `dx` moves the ball along x |
| `lift` | prismatic, axis 90°, −0.03..15 m | `dy` is the height of the ball centre above its resting height (rest: centre at y = radius) |
| `side-turn` | fixed, `abductionDeg` 90 | turns the frame so that u points to +z |
| `side` | prismatic, axis 0°, −15..15 m | `dx` moves the ball along z (lateral drift) |
| `axis` | revolute, −90..90° | the spin axis, lateral (+z) at rest; `angleDeg` and `abductionDeg` tilt it for side spin |
| `spin` | revolute, `continuousTwist` | `twistDeg` spins the ball about the axis; **positive twist is topspin** (top of the ball moves towards +x). Carries the 0.27 kg point mass |
| `press` | prismatic, axis 90°, 0..0.03 m | the contact pole (at the bottom at rest, i.e. at local (0, −r) of `spin`); `dy` presses it towards the centre |
| `panel-1` … `panel-8` (beach: `panel-18`) | fixed | one bone per panel at the ball centre, so the 2D drawing re-sorts the panels by depth while the ball spins |

The frame of `spin` at rest is u = +z, v = +y, w = −x.

Squash: at 1:50 and 1:100 every panel is cut flat 30 mm above the contact pole and the cap below is sliced (1:50: 4 slices of 7.5 mm, 1:100: 2 slices of 15 mm; the outer strips of the beach ball start with one thicker slice). The slices are skinned between their panel bone and `press` with weights 1 − h/0.03, so `press.dy = 0.03` gives a true flat and smaller values a flatter cap. To squash the ball against something, turn the pole to it with `spin.twistDeg` (pole direction in the x-y plane: twist 0 = down, +90 = back (−x), 180 = up, −90 = ahead) and set `press.dy`. On the floor also lower the centre by the same amount (`lift.dy = −press.dy`). 1:200 and 1:500 are rigid (a 30 mm squash is 0.15 mm on paper).

### Anchors

| Anchor | Bone | Local (x, y) | Kind | Use |
|---|---|---|---|---|
| `centre-mark` | `side` | (0, 0) | attachment | **ball centre** in the frame that does not spin: attach trails, labels, shadows |
| `top` | `side` | (0, r) | attachment | top of the ball, not spinning |
| `centre` | `spin` | (0, 0) | load | ball centre and centre of mass (loads) |
| `floor-contact` | `press` | (0, 0) | contact | contact pole on the floor (y = 0 at rest) |
| `strike` | `press` | (0, 0) | load | contact pole where a hand or forearm meets the ball |

### Poses

| Pose | Offsets | Contacts | Loads |
|---|---|---|---|
| `resting` | none (centre at y = r) | `floor-contact` | none |
| `in-flight` | `lift.dy` 2.6 | none (ballistic) | none |
| `spike-contact` | `lift.dy` 3.0 (beach 2.9), `spin.twistDeg` 110 (pole 20° above the horizontal, behind the ball), `press.dy` 0.024 (beach 0.03) | none (ballistic) | `hand-strike` at `strike`: 729 N (beach 495 N), 20° downwards |
| `floor-bounce` | `lift.dy` −0.012, `press.dy` 0.012 (beach 0.008) | `floor-contact` | `impact` at `centre`: 181 N (beach 56 N) downwards |

### Clips

| Clip | Duration, fps, loop | What moves |
|---|---|---|
| `spin-topspin` | 0.2 s (beach 0.25 s), 120, loop | `spin.twistDeg` 0 → 360 in four linear quarter turns at flight height; phase `revolution` ballistic |
| `spin-float` | 1.2 s, 60, loop | near-still wobble: `side.dx` up to ±0.04 m, `lift.dy` ±0.015 m, `spin.twistDeg` 0..5°, smooth |
| `squash-contact` | 0.04 s, 500, once | approach 0–0.01 s, contact 0.01–0.02 s (beach –0.022 s) with `press.dy` rising to the pose value and back, release with travel along the 20° line and beginning topspin; track `load:hand-strike` half-sine (peak 1.571 × mean) |
| `bounce` | 1.6 s (beach 0.92 s), 60, once | drop from 1 m (parabolas by `in`/`out` eases), contact with `floor-bounce`, rebound to 0.63 m and 0.40 m (beach 0.12 m and 0.014 m); contact spans on `floor-contact`; track `load:impact` |
| `wind-drift` (beach only) | 2 s, 30, loop | gust wobble: `travel.dx` up to 0.09 m, `side.dx` ±0.06 m, `lift.dy` ±0.02 m, slow turn up to 14° |

For a real flight the site moves `travel`, `lift` and `side` itself and loops `spin-topspin` or `spin-float` for the look of the spin; the clips are deviations around a point, not trajectories.

### Representations and volumes

- 1:50 and 1:100: one `body` shape per panel in all three views, in two tones, so the drawing is the projection of the 3D panels at every pose (spin and squash read the same in side elevation, front elevation and plan). The shape lists are authored far to near for each view.
- 1:200 and 1:500: one round outline in a mean tone (1.05 mm and 0.42 mm on paper).
- Volumes: closed `polyhedron` solids from the centre to the cover per panel (1:50 40 / 28 solids, 1:100 24 / 22, 1:200 8 / 18, 1:500 two half balls). Thermal list: one thin cover shell per panel bound to `panels-yellow` or `panels-blue`. Structure list: the rigid panels as member of `spin`, a mass marker, a contact joint at the pole.

## 2. `volleyball-net-system`

Frame: the net plane is x = 0, the net runs along z, the court centre is the origin. Sidelines at z = ±4.5 m, posts at z = ±5.5 m. "Left" is +z.

### Dimensions (FIVB Rule 2, literature unless noted)

| Part | Dimension |
|---|---|
| Net | 9.50 m long (z −4.75..4.75), 1.00 m deep; top at 2.43 m (men) or 2.24 m (women), measured at the centre |
| Mesh | black, 10 cm squares, 3 mm cord; field 0.88 m between the bands |
| Top band | 7 cm white two-fold canvas, steel cable 5 mm inside (cable at 12 mm below the net top) |
| Bottom band | 5 cm white, rope 5 mm inside (15 mm above the net bottom) |
| Side bands | 5 cm × 1.00 m, above the sidelines (z 4.45..4.50 on each side) |
| Antennas | 1.80 m long, Ø 10 mm fibreglass, 18 stripes of 10 cm red and white, on the outer edge of the side bands (axis z = ±4.505), top 0.80 m above the net |
| Posts | round steel CHS 114.3 × 5.0 mm S235, 2.55 m high, 1.00 m outside the sidelines; padding Ø 0.17 m from 0.02 to 1.95 m (authored estimate) |
| End dowels, collars | 20 mm dowels in the net ends, two clamping collars riding with the net height (authored) |
| Masses | post 34.4 kg + padding 2.6 kg each, net parts with mesh 4.75 kg, antennas 0.27 kg each: 79.29 kg (authored estimate, steel from EN 10219-2) |

The floor sockets belong to the hall and are not part of the asset; the posts are clamped at floor level.

### Rig (`structural`, root `floor`)

| Bone | Parent | Rest | Joint | Meaning |
|---|---|---|---|---|
| `floor` | — | origin | fixed | hall floor |
| `post-left` | `floor` | (0, 0, +5.5), up, 2.55 m | revolute ±2° | left post with padding; section CHS 114.3 × 5.0 (A 17.17 cm², I 256.9 cm⁴) |
| `post-right` | `floor` | (0, 0, −5.5), up, 2.55 m | revolute ±2° | right post |
| `net-height` | `floor` | (0, 2.43, 0) | **prismatic, axis 90°, −0.43..+0.02 m** | origin at the middle of the net top; `dy` 0 = 2.43 m (men), −0.19 = 2.24 m (women), −0.43 = 2.00 m. Carries bands, cable, rope, dowels, collars and the mesh |
| `pocket` | `net-height` | (0, −0.52, 0) | prismatic, axis 0°, −0.1..0.3 m | `dx` pushes the middle of the mesh across the net plane (+x); nested mesh rectangles follow with weights 0.3, 0.65 and 1 (1:50) |
| `antenna-left` | `net-height` | (0, −1.0, +4.505), up, 1.8 m | revolute ±15° | left antenna; `angleDeg` nods it across the net plane |
| `antenna-right` | `net-height` | (0, −1.0, −4.505), up, 1.8 m | revolute ±15° | right antenna |

### Anchors

| Anchor | Bone | Local (x, y, z) | World at 2.43 m | Kind |
|---|---|---|---|---|
| `net-top-centre` | `net-height` | (0, 0, 0) | (0, 2.43, 0) | attachment |
| `net-bottom-centre` | `net-height` | (0, −1.0, 0) | (0, 1.43, 0) | attachment |
| `top-band-left-end` / `top-band-right-end` | `net-height` | (0, 0, ±4.75) | (0, 2.43, ±4.75) | attachment |
| `sideline-left-top` / `sideline-right-top` | `net-height` | (0, 0, ±4.5) | (0, 2.43, ±4.5) | attachment |
| `antenna-left-top` / `antenna-right-top` | `antenna-*` | (1.8, 0) | (0, 3.23, ±4.505) | attachment |
| `post-left-top` / `post-right-top` | `post-*` | (2.55, 0) | (0, 2.55, ±5.5) | attachment |
| `mesh-centre` | `pocket` | (0, 0) | (0, 1.91, 0) | load (ball and wind push) |
| `socket-left` / `socket-right` | `post-*` | (0, 0) | (0, 0, ±5.5) | support, fixed |

All net anchors ride with `net-height`, so they are right at every net height.

### Poses

| Pose | Offsets | Loads |
|---|---|---|
| `men-2-43` (default) | none | cable 2500 N and rope 500 N pulling each post inwards (`fzN`, at 2.418 m and 1.445 m) |
| `women-2-24` | `net-height.dy` −0.19 | the same pulls at 2.228 m and 1.255 m |
| `ball-in-net` | `pocket.dx` 0.18 | cable 2800 N, rope 650 N, `ball-push` 74.2 N at `mesh-centre` |
| `wind-bellied` | `pocket.dx` 0.05, antennas −1° | pulls as for men, `wind-push` 62 N |
| `net-recoil` (key) | `pocket.dx` −0.05 | pulls as for men |

### Clips

| Clip | Duration, fps, loop | What moves |
|---|---|---|
| `ball-into-net` | 1.2 s, 60, once | taut 0–0.05 s, pocket to 0.18 m at 0.13 s, recoil to −0.05 m at 0.30 s, ringing 0.022 m and −0.009 m, still from 0.8 s; track `load:ball-push` half-sine |
| `wind-ripple` | 2.4 s, 30, loop | belly 0.05 → 0.075 → 0.04 → 0.02 m, antennas nod between −0.4° and −1.6°; track `load:wind-push` |
| `lower-to-women` | 8 s, 30, once | collars released, `net-height.dy` 0 → −0.19 m between 1.5 s and 6.5 s, clamped |

### Physics

- Structure: each post is a cantilever clamped in its socket. Cable 2500 N and rope 500 N (authored estimates in the range of the EN 1271 strength test) give a socket moment of 6.8 kNm, 151 MPa in the tube wall (64 % of 235 MPa, confirmed by the solver) and about 25 mm of deflection at the post top at 2.43 m (hand value). The deflection is stated in the texts and not drawn, because the default pose has to be one connected body. Ball push: 0.27 kg from 20 m/s to 2 m/s back in 80 ms = 74 N mean. Wind: 40 Pa at 8 m/s on 9.5 m² with a solidity of about 0.16 = 62 N.
- The rig is a tree, so the net weight reaches the floor through `net-height`, not through the posts. The inward pulls on the posts are the loads that matter and are applied in every pose.
- Thermal: five passive regions (`post-steel` 0.66 m², `post-padding` 2.1 m², `net-bands` 2.6 m², `net-mesh` 1.572 m² as exchange area of the cords, `antennas` 0.113 m²), reference environment `office-neutral`, 0 W.

### Representations and volumes

- Front elevation carries the drawing: posts, padding, collars, bands, the mesh as a transparent panel with every 10 cm cord as a line (1:50 at 2 mm, 1:100 at 1 mm, 1:200 every second cord, 1:500 a plain tone), cable and rope ends as strokes, antennas striped at 1:50 and as strokes from 1:100.
- Side elevation: the near padded post, its collar and the antenna above it. Plan: two posts and the net as a line.
- Volumes: posts as cylinders in padding sleeves (1:200 and 1:500: a solid padded cylinder with the bare tube on top), bands and mesh as declared sheets, cable, rope, dowels and antennas as slender solids. The mesh pocket is typified as nested rectangles cut along the cords that translate in terraces (three at 1:50, two at 1:100, one at 1:200 and 1:500).

## 3. Validation

| Check | Result |
|---|---|
| `🩺️check` per asset (validation, every pose, 9 instants per clip, thermal, structure, 7 views × 3 viewpoints, print suitability at all four scales) | ✓ for all three, every scale suitable under `office-laser` |
| Measured volume rules (`checkVolumes`: silhouette, bounds, monotonic, cross-scale, thermal and structure coverage, connected), run by `🧰️scripts/ball-net/volumes.sh` | 0 findings for all three; drawing against body IoU 0.98–1.00 in every view and scale |
| Structural solve (`physics.ts`) | net at 2.43 m: socket moment 6767.5 Nm, 150.6 MPa in each post, residual 0; ball in the net: 171.5 MPa; resting ball: 2.65 N at the contact pole |
| Catalog-wide tests | see the section below |

### Catalog-wide tests

Run with `🧰️scripts/ball-net/tests.sh` (Vitest through the pinned bun). The repo MCP `run`/`test` tools were not available in this session and `repo exec` did not get past reading the project graph under the machine load, so the cases were started with `repo tools exec bun -- node_modules/vitest/vitest.mjs run …`.

| Test cases | Scope | Result |
|---|---|---|
| `✅️asset-validation`, `🧬️schema-conformance`, `🏷️tag-titles`, `⚡️asset-power`, `🕳️valid-range-coverage` | whole catalog (380 assets) | 5 files, 188 tests passed |
| `🧊️catalog-silhouette` (IoU ≥ 0.92, Hausdorff ≤ 2 features, sharp oracle; presentation pose and every named pose) | `-t volleyball` | the three assets pass both tests each (8 passed with the two courts); the one failure is `volleyball-player` (1:50 elevation Hausdorff 23 mm), an asset of another worker |
| `🌡️catalog-physics` | `-t volleyball` | 13 passed |
| `🧊️model-catalog` (GLB, FBX, model JSON, ZIP in every pose, clip, scale and mode; watertight scenes, falling budgets) | `SEMIO_STAFFAGE_MODEL_ASSETS` = the three assets | 5 passed |
| `🧊️three-views`, `🧊️model-silhouette`, `🧊️model-roundness`, `🧊️thermal-scenarios`, `🌤️reference-environment`, `📐️plan-dimension`, `🧊️chain-state`, `💨️transport-field`, `🎭️style-scales`, `🎭️style-schema`, `🔭️multiview-coverage` | `-t volleyball` | 11 passed; the one failure is `volleyball-player` in `🧊️three-views` (`spread-front-x-plan-y`), an asset of another worker |
| Manifest rows (`validateManifest` on the three rows, `rows.ts`) | the three rows | valid, total power 0 W each |

Not run: the whole-catalog runs of `🧊️catalog-silhouette`, `🧊️three-views` and `🧊️model-catalog` over all 380 assets (hours under the current load), and the whole-catalog `🩺️check` without `--asset`.

One file outside the asset folders had to change: `🧫️fixtures/🧊️catalog-silhouette/🔣️.json` lists `beach-volleyball`, `volleyball` and `volleyball-net-system` in `everyPose`, because that test requires every asset that draws `body` shapes to be listed there.

## 4. Generator scripts (kept)

`🧰️scripts/ball-net/` in this ticket folder:

| File | Purpose |
|---|---|
| `common.py` | texts, rounding, closed radial meshes, atomic asset writing, manifest row |
| `rows.ts`, `tests.sh` | manifest row validation, Vitest cases with a log in `🗑️generated/ball-net/` |
| `ball.py`, `ball_texts.py` | both balls: panel layouts, cap slices, cover shells, rig, poses, clips, texts |
| `net.py`, `net_texts.py` | the net system |
| `manifest.py` | puts the three rows of `rows/*.json` into `🗂️catalog/🔣️.json` in one read-modify-write that touches only these rows |
| `check.sh`, `volumes.sh` + `volumes.ts`, `physics.ts`, `preview.sh` | catalog check, measured volume rules, structural and thermal print-out, previews into `🗑️generated/ball-net/` |

Regenerate with `python3 ball.py && python3 net.py && python3 manifest.py` from that folder (`ball.py` and `net.py` write `rows/<id>.json`, which `manifest.py` reads; the `rows` folder is generated and was deleted).

## 5. Limits

- The 2D paint order of the ball panels is authored for the rest pose and re-sorted by the nearest point of each panel while the ball turns; at some spin angles a far panel edge can paint over a near one by a fraction of a millimetre on paper. The 3D model is always right.
- The squash is a geometric flattening of the contact cap (no bulge at the equator, no solved shell).
- The mesh pocket moves in terraces; seen from the side at 1:50 the terraces are separate lines about 1.2 mm apart.
- The indoor ball's eight panels are typified as twisted gores; the real swirl layout has two interlocking groups of four.
- Contact times, squash depths, cable and rope pulls, rebound on sand and the wind push are authored estimates; nothing is measured.
