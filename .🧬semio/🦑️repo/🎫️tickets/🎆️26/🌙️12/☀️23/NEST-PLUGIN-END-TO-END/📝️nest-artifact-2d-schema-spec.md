# 📐️ nest2d frozen schema (owner: nest-artifact-2d)

Root `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d` (= `$N`). Template `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d` (= `$W`): copy structure and conventions (serde-like derives, canonical_json, externally tagged enums, camelCase, emoji docstrings, no comments inside definitions, fixtures, oracles), never its domain. Schema id `s.nest.nest2d`, extension `nest2d`, crates `semio-s-artifact-nest-2d*`. Lengths mm, angles degrees, mass kg. Collections in canonical ascending id order; placements ordered by (partId, copy). Numbers finite; engine crate types never appear in the schema.

## Snapshot `Nest2dSnapshot { parts: Vec<Nest2dPart>, stock: Vec<Nest2dStock>, rules: Nest2dRules, placements: Vec<Nest2dPlacement> }`

- `Nest2dPoint = [f64;2]`
- `Nest2dSegment` (external tag): `Line{to}`, `Arc{to, bulge}` (DXF bulge = tan(sweep/4)), `Cubic{control1, control2, to}`
- `Nest2dContour { start: [f64;2], segments: Vec<Nest2dSegment> }` closed implicitly by a line back to `start` if the last `to` differs.
- `Nest2dOrientation`: `Fixed` | `Step{degrees}` | `List{degrees: Vec<f64>}` | `Free`
- `Nest2dPart { id: String, label?: String, outline: Nest2dContour, holes: Vec<Nest2dContour>, quantity: u32, priority: i32, value: f64, orientation, mirrorable: bool, grainDegrees?: f64, material?: String, thickness?: f64, spacing?: f64, allowedStockIds: Vec<String> (empty = all), group?: String, minimumGrade?: u32 }`
- `Nest2dStockOutline`: `Rectangle{width,height}` | `Contour(Nest2dContour)`
- `Nest2dZoneKind`: `Defect` | `Quality{grade: u32}`
- `Nest2dZone { id, kind, outline: Nest2dContour }`
- `Nest2dMargin { left, right, top, bottom }`
- `Nest2dStock { id, label?, outline: Nest2dStockOutline, holes: Vec<Nest2dContour>, zones: Vec<Nest2dZone>, quantity: u32, cost: f64, material?, thickness?, grainDegrees?, remnant: bool, margin }`
- `Nest2dObjective`: `MinimiseExtent` | `MinimiseCount` | `MinimiseCost` | `MaximiseValue`
- `Nest2dCorner`: `BottomLeft` | `BottomRight` | `TopLeft` | `TopRight`
- `Nest2dRules { spacing, kerf, objective, partInHole: bool, commonLine: bool, guillotine: bool, startCorner, workLimit?: u64, seed: u64 }`
- `Nest2dPose { x, y, angle, mirrored: bool }`  (world = rotate(angle, mirror?(p)) + (x,y); mirror negates x before rotation)
- `Nest2dPlacement { partId, copy: u32 (0-based), stockId, stockCopy: u32, pose, pinned: bool }`
- `Nest2dInstanceKey { partId, copy }`

Grades: higher is better. Stock area outside every quality zone is top grade (satisfies any requirement); a `Quality{grade}` zone lowers its area to `grade`; where quality zones overlap the lowest grade applies. A part with `minimumGrade` must lie entirely on area of at least that grade; a part without it may lie anywhere. Defects are forbidden to every part.

## Mutations (event, exact inverse; folder per mutation as in $W)

| kebab | payload | inverse |
| --- | --- | --- |
| create-part | part | delete-part |
| delete-part | id (also removes its placements) | create-part, then move-placements(removed rows) |
| change-part | part (same id, full record) | change-part(old), then move-placements(dropped rows) |
| create-stock | stock | delete-stock |
| delete-stock | id (also removes placements on it) | create-stock, then move-placements(removed rows) |
| change-stock | stock | change-stock(old), then move-placements(dropped rows) |
| change-rules | rules | change-rules(old) |
| move-placements | placements (upsert each by (partId,copy); keys unique) | move-placements(old rows that existed) and/or unplace-placements(keys that did not) |
| set-placements | placements (replace whole list; accept-run) | set-placements(old) |
| pin-placements | keys | unpin-placements(changed keys) |
| unpin-placements | keys | pin-placements(changed keys) |
| unplace-placements | keys | move-placements(removed rows) |
| replace-content | snapshot (import) | replace-content(old) |

Only set-placements restores a whole list; every other inverse restores exactly the rows it touched, so another user's later moves survive.

Reject (typed refusal, no change): duplicate id or key, unknown id/key, quantity < 1, copy >= part quantity, stockCopy >= stock quantity, non-finite or negative dimensions, degenerate contour. Lowering a part's quantity drops placements with copy >= quantity; lowering a stock's quantity drops placements with stockCopy >= quantity; inverses restore them. No-op mutations follow what the template does.

## Inference `s.nest.nest2d.solve` (derived, never persisted)
Result `{ placements: Vec<Nest2dPlacement>, unplaced: Vec<Nest2dInstanceKey>, metrics: { utilisation, usedStockCount, usedLength, placedCount, unplacedCount, cutLength, pierceCount }, violations: Vec<{kind, instances}> }`.

## Ephemeral (not persisted shared)
- presence: selection and held (dragged) instance keys, hovered key, cursor.
- transient: run state (phase, live placements, best placements, metrics, improvement history, amendments).
- config: camera, pinOnDrop (default true), snapping, showLabels, active tool.
