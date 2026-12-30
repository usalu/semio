# 🍂️ Report engine-season-2

## Done (live)
- Colour: filled shapes without material take region → claiming tissue → main solids of the bone; grey rule in the season check.
- New optional fields: `Look.girth` (also in weather), `StageBody.pose` / `WeatherBody.pose` (weather from strength 0.5; its snow loads scale with snow), `$` for whole ids, courses of 2 to 9 values.
- Attachment (m05, m06): judged at every eighth of every stage, also by `check --static`; parts carry each other; solids resting on the ground are attached; the shared tessellation halves its CPU time (atlas-cedar 1:50 6.0 → 3.2 s).
- Season-word rule: German "reif", "Ernte", "Mai", "März", "August" only at a word start ("Pflanzstreifen", "Mais" pass).
- Drawings (`✏️drawing`, `🔭️standing`): depth grid (256 cells) of the filled solids; hidden solids left out; authored shapes belong to the tissues of the solids they depict; strokes clipped to what is drawn; fully visible organs drawn over their carrier; check finding for leaf or flower shapes that outlive their solids.
- `sharp` declared in the staffage `package.json`.

## Proof
- 18/18 adapter scenarios against the python oracle (numpy, shapely, python-jsonschema; `.venv/bin/python`). New vectors: exact ids, girth, axis, strokes, pose, courses, hang, standing, sight, words, colour. trimesh is not installed: standing and sight are checked against an analytic ray and sphere intersection.
- Sheets looked at (`🗑️generated/proof/<asset>-A.png`): common-ash, japanese-cherry, hornbeam-hedge, crab-apple, hydrangea. No slabs; crab-apple bare in dormant, bud-burst; blossom on the cherry face; hedge is a closed wall.
- `tsc` over the season files passed after the first round (girth, pose, ids). It was NOT run on the later changes (attachment rule, courses, standing and visibility, ownership): the capacity grant never came.

## Open
- A partly visible twig is drawn whole (up to half hidden) or not at all; true tapered runs of a loft are not built.
- Hedge: short twig ends and leaf strokes still show on the wall; they poke out of the authored leaf masses. Hydrangea: the authored canes show where the lower masses leave gaps.
- crab-apple fails attachment in fruit-green and autumn-colour (23 findings at 1:50: leaf solids detached as they are resized): the modeller's file, newly visible in `--static`.
- Parts on a girthed or shrunk surface do not move with it.
- Calendar (m14): a plant that keeps its growth cannot close its year without a reset; by design of a looping year.
- Kit defects of m04 and m11 (`lifted`, `readPlant`, `coneDeg`, loft radii) and the coarse attachment mesh on ellipsoids (m11 #4) are untouched.
- `speed` (outlines) was not contacted; `body` shapes now list fewer solids.
