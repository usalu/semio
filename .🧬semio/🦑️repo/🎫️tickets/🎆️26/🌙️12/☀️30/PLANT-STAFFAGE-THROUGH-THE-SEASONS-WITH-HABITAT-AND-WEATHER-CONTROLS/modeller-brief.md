# 🌸️ Modeller brief: the seasons of your plants

Read in this order: `brief.md`, `modelling-guide.md`, the twin `S/🧬️schema/🍂️season/🟦️.ts`, the rows of your plants in `audit-plants.md`, and the habitat file of each plant (`🌱️habitat/🔣️.json`): its `calendar` descriptions are your specification, its `authored` stage is what the asset file shows.

For each of your plants, one after the other, finish it before the next:

1. Look at the plant as it is (1:50 elevation, front, plan, axonometric) and at its solids by material. Decide the tissues. Marks without a material (the audit counts them as ambiguous) go to a tissue through `strokes` id prefixes.
2. Handcraft the parts this species needs, with its own numbers: its winter branching, buds, catkins or flowers, young leaves, fruit, retained dead leaves, fallen leaves, snow. No two species share a parameter set. A plant drawn in blossom needs its summer crown, a plant drawn in summer needs its blossom. Where the kit lacks something, write it in your own script (`T/scripts/<asset>.ts`); improve the kit itself only for a real defect, and re-read it before editing.
3. One `StageBody` per calendar stage, with courses inside a stage (leaves growing, colour running, leaves falling) so that dragging the day is a steady change: the end of a stage must equal the begin of the next as closely as the species allows.
4. Weather: `snow` for every plant that can get snow, `drought` for every leafy plant, `frost` where frost marks it (blackened magnolia tepals, collapsed banana or hosta leaves).
5. Colours: daylight colours of bark, twig, leaf (sun and shade, spring, summer, autumn), petal, fruit, taken from descriptions or colour charts of the species, never pure or neon.
   - Season file `poses` (required): a season-free title per pose that makes sense all year ("Calm"/"Windstill"), naming the default pose; leave out poses that are a season or its load; give `summary` when the asset summary names a season; every stage body has the calendar's `title`.
   - Judge detail with `--bare` (large tiles, figure only) and one running stage with `--bare --stages <id> --progress 0,0.25,0.5,0.75,1`.
6. Swatches for all five styles.
7. Validate, then render ALL stages at 1:50 in all four viewpoints and at 1:100, 1:200, 1:500 in elevation and plan, plus one style, and LOOK at every sheet. Ask of each picture: would an arborist name species and month? Do twigs grow out of wood? Do blossoms sit where this species carries them (spurs, shoot ends, old wood)? Is the bare crown the same silhouette family as the leafed one? Is anything floating, spiky, uniform, mechanical, too dense or too thin? Fix and look again until nothing is left to fix.

Never edit the asset file, the habitat file, the schema or the engine; report a defect there (one line, exact place) in your report. If the calendar lacks a stage the plant really shows, say so in the report and go on. Report: `T/report-<your-name>.md`, per plant at most 10 lines: parts, decisions per scale, validator output, sheets looked at, doubts.

**Organs** (coordinator): pieces that belong together (petals, stalk and calyx of one flower; a shoot with its leaves; a bunch of keys) share one organ: same id after the first word (`spike-27`, `stalk-27`) or the tag `organ-<name>` (tags are slugs). An organ appears, falls and grows as one. Never leave a head without its stalk.
