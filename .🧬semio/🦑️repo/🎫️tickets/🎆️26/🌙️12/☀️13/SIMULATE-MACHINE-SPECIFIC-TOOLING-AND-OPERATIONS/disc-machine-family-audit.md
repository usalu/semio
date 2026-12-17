# Mounted Disc-Cut Machine Families — 2026-12-13

All machines below still produce `MeasureRecipe::DiscCut`, which `🧬️schema/💡️inferences/🦀️.rs:664-675` turns into one static cylindrical `ProcessMeasure::Cut` at a calculated pose. The durable measure does not carry the named machine's cut-height, travel, fence, support, guards or motion proof. Catalogue rules provide useful rating checks but do not establish that the moving machine reaches the selected live workpiece or remains clear of other members.

| Installed capability | Orientation and ratings | Missing machine-specific proof |
| --- | --- | --- |
| Wood `miterSaw.miterCut` | Miter angle, diameter, kerf; max cut depth and width | Swivelling/pivoting or sliding path, finite stroke, fixture/fence and clamp/offcut; rating checks alone do not prove an angled cut |
| Metal `coldSaw.coldCut` | Miter angle, diameter, kerf; max depth and diameter-to-reach rule | Downward pivot trajectory, vise/contact and stock support, arm/guard clearance and actual swept cut |
| Metal `angleGrinder.grindCut` | EdgeOn, disc diameter, kerf, max depth and reach rule | Handheld start/feed/exit, guard/handle envelope and selected-bar cut; no fixed machine motion is encoded |
| Concrete `diamondSaw.crosscut` | EdgeOn, diamond diameter, kerf, max depth and reach rule | Feed/exit and diamond head, guard/handle clearance, declared cured-concrete evidence |
| Concrete `wallSaw.wallCut` | EdgeOn, diameter, kerf, max depth and rail length | Real rail placement and carriage travel, anchors, wall face and guard/support proof |
| Concrete `floorSaw.floorCut` | EdgeOn, diameter, kerf, max depth, frame-support warning | Blade elevation and travel, wheel/guard/contact support, full lead/exit and certified concrete |
| Robotic gantry `saw` | EdgeOn, diameter, kerf, sawDepth, bed dimensions and reach rule | Tool mount orientation, gantry-axis travel and head/fixture collision; bed dimensions do not prove motion |

Descriptions and parameters are sourced from `🪵️wood/🦀️.rs:139-144`, `🔩️metal/🦀️.rs:126-136`, `🧱️concrete/🦀️.rs:125-142`, and `🤖️robotic/🦀️.rs:201-205`. Generic disc orientation is real installed data and should be retained, but it does not certify the swept trajectory. The separate concrete surface grinder is also a DiscCut with Axial orientation; it is a surface-finishing process and must not be interpreted as a saw.

## Priority: square cold-saw crosscut

Start with `coldSaw.coldCut` at explicitly zero miter on one certified aligned mild-steel rectangular bar. Define a finite pivot axis and angular stroke, fixed blade radius/kerf and blade-local placement, positive clamped and free-offcut lengths, rated depth, a modeled vise/fence and guard/head envelope. Validate full disc sweep reaches both sides of the intended square cut with no ambiguous offcut, and collision of the moving disc, guard and head against every other live member. A static disk or a box made from maximum depth is insufficient. Support nonzero miter, tubes and profiles only under separately proven geometry. Reuse certified two-box material-preserving final-output construction only if the physical sweep proves it; a partial angular sweep needs exact B-rep validation and cannot be replaced by a rectangular cut.

The neutral fixture should specify blade and pivot geometry, valid square result and volume/kerf via an independent geometry library; include unreachable depth, incomplete stroke, wrong material, near-edge or unclamped offcut, guard-only obstruction, nonzero miter refusal and retained-prefix replay. A bounded planner, actual native B-rep topology/volume and partial-motion test, direct + pointer editor route, descriptor/Flow/SQLite round trips and cancellation/atomicity are required before claiming executable support. This is a recommended bounded scope, not an assertion that the current kernel already proves the swept pivot. No build or production edit was made.
