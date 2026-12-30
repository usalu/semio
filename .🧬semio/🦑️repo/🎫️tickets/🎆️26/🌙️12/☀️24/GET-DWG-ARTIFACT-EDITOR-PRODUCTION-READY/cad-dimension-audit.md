# Linear dimension orientation audit

In `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🦀️.rs`, linear dimension creation chooses horizontal or vertical solely by comparing the third click's offsets from the midpoint (lines 584–587). A user can therefore change the measured component merely by moving the dimension line placement along its own direction.

Repro: choose Linear Dimension, select endpoints (0,0) and (100,0), then place the dimension line at (200,20). The heuristic chooses vertical rotation because 150 > 20, measuring the zero vertical separation instead of the intended horizontal distance 100. A click at (50,20) chooses horizontal.

Add a language-neutral fixture for horizontal and vertical endpoint pairs and dimension-line placements far along the dimension line, asserting the intended orientation and measurement, and compare the persisted dimension with an independent CAD reader such as ezdxf. Provide an explicit orientation choice or derive a stable orientation from the measured points rather than longitudinal placement. Source-derived; no desktop reproduction or test was run.

The shared linear layout now selects the measurable axis for axis-aligned and nearly axis-aligned endpoint pairs. Diagonal measurements retain placement-based selection. The preview draws both extension lines, the dimension line and its measurement using the same orientation passed to native entity creation. Six neutral placements agree with Three.js in run 20261227T014428501Z-1848-dywfry. The preview and native entity regression sources parsed in run 20261227T014455873Z-4817-zfsvt2. Native execution is pending.
