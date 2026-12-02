# Manga appliances, chunk 58

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| pendant-lamp | 1:50 | 6/6/6 | 6 | 0.0% | 0.5% | 0.7% |
| pendant-lamp | 1:100 | 6/6/6 | 6 | 0.0% | 1.1% | 1.5% |
| pendant-lamp | 1:200 | 5/5/5 | 5 | 0.0% | 0.0% | 0.0% |
| pendant-lamp | 1:500 | volume only | 5 | — | 0.0% | — |
| room-thermostat | 1:50 | 9/9/9 | 9 | 3.0% | 3.0% | 0.0% |
| room-thermostat | 1:100 | 6/6/6 | 6 | 3.0% | 3.0% | 0.0% |
| room-thermostat | 1:200 | volume only | 6 | — | 3.0% | — |
| room-thermostat | 1:500 | volume only | 6 | — | 3.0% | — |
| server-rack | 1:50 | 40/40/40 | 40 | 0.3% | 0.7% | 0.0% |
| server-rack | 1:100 | 40/40/40 | 40 | 0.7% | 0.1% | 0.0% |
| server-rack | 1:200 | 24/24/24 | 24 | 1.0% | 0.5% | 0.0% |
| server-rack | 1:500 | 24/24/24 | 24 | 1.5% | 1.5% | 0.0% |
| shower-head | 1:50 | 19/19/19 | 19 | 1.5% | 0.5% | 0.0% |
| shower-head | 1:100 | 19/19/19 | 19 | 2.7% | 2.7% | 0.0% |
| shower-head | 1:200 | 16/16/16 | 16 | 3.4% | 2.7% | 0.0% |
| shower-head | 1:500 | volume only | 16 | — | 3.5% | — |
| split-ac-indoor-unit | 1:50 | 10/10/10 | 10 | 0.5% | 0.1% | 0.0% |
| split-ac-indoor-unit | 1:100 | 10/10/10 | 10 | 0.5% | 0.3% | 0.0% |
| split-ac-indoor-unit | 1:200 | 5/5/5 | 5 | 0.5% | 0.5% | 0.1% |
| split-ac-indoor-unit | 1:500 | volume only | 4 | — | 0.5% | — |

## Pose and clip samples

- pendant-lamp dimmed switch-on-warm-up 0.35 s
- room-thermostat calling turn-up 0.35 s
- server-rack full-load load-ramp 0.35 s
- shower-head running turn-on-and-run 0.35 s
- split-ac-indoor-unit cooling start-cooling 0.35 s

Checked the pendant drop, wall thermostat, rear rack mesh, shower hose bight and split-unit flap in the native scale and operating-state views. The cooling pose opens the flap below the casing. The small wall control is represented by its volume at 1:200 and 1:500.

## Scoped catalog check

styles 6, renditions 5, scales 15, manifest rows 5, problems 0, 1.1 s
