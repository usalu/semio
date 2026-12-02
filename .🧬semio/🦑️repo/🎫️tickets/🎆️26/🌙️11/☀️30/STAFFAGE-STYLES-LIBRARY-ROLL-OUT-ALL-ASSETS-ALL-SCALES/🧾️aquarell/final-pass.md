# Aquarell final pass

The exact coverage gate passed for all 382 catalog assets. All 81 queue groups have a signed review and a done marker. The catalog contains 1,444 eligible 2D renditions and 1,528 3D renditions, including 84 volume-only scale entries.

| Denominator | 2D drawings | 3D volumes | Volume only |
|---|---:|---:|---:|
| 1:50 | 382 | 382 | 0 |
| 1:100 | 382 | 382 | 0 |
| 1:200 | 375 | 382 | 7 |
| 1:500 | 305 | 382 | 77 |

## Final figure and vehicle corrections

- The city car’s glazing now follows the open hatch. The final front-view silhouettes agree within 1.2% at all four scales. [City-car comparison](city-car-hatch.md)
- The 1:500 fanning figure’s wrist bindings reduced the plan-edge shortfall at 1.50 s from 13.08% to 2.70%. [Fanning comparison](standing-adult-fanning.md)
- The cyclist, e-scooter rider and knitter have separate shoulder, elbow and wrist marks at 1:500. Measured arm-only edge differences reached 51.8, 52.0 and 46.9 mm respectively. [Coarse arm comparison](coarse-arm-bindings.md)
- Ground washes appear on paper in the 2D views. The 3D bodies retain their ground contacts and bounds. [Scale rules](../🎚️aquarell-scale-rules.md)

## Last group reviews

The component reviews cover 63–74. Inspection led to changes to the stone-step foundation, the garage-door shaft supports, the landing guard on the spiral stair, and the rim closing the expansion-vessel cage. Each corrected part passed a fresh visual and numeric review. [Stone steps](68-components.md) · [Garage and spiral stair](69-components.md) · [Expansion vessels](72-components.md) · [Final components](74-components.md)

Machinery groups 75–78 include the mixer, excavator, forklift, pumpjack, scissor lift and tower crane. The scroll compressor’s sight-glass bezel restored its lateral envelope. Correcting the wheel-loader cutting edge reduced its sampled loading-cycle elevation deviation to 0.6%. [Mixer and excavator](75-machinery.md) · [Forklift](76-machinery.md) · [Compressor](77-machinery.md) · [Crane and loader](78-machinery.md)

Group 79 covers standing and ready-stance samples of both volleyball players. Group 80 covers both stitched balls, the beach and indoor courts, and the net. At peak impact the net pocket reached 0.184 m against the realistic 0.181 m. [Players](79-humans.md) · [Equipment](80-objects.md)

## Whole-style checks

The exact gate ran with `🧰️rollout-status.py --style aquarell --require-complete` under PTY 70001. It exited 0 with 382 of 382 assets complete and the expected counts at all four scales.

The final strict catalog gate validated Aquarell along with the other four styles. It reported zero problems across 1,910 renditions and 382 manifest rows. The native volume and Ajv schema checks also passed. [Final catalog verification](../📋️rollout-status.md)
