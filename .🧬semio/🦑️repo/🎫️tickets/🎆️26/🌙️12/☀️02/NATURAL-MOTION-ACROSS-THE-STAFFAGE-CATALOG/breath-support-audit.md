# Respiration and active support audit

Compared live evaluateDrawing against a structured clone with only thermal.respiration.motion = []. The probe samples eight midpoint phases per contact span, sharing every sampled time among all active spans in a clip. Each reported value is the greatest same-time 3D anchor displacement attributable to respiratory offsets; it is not the span's total travel, ground clearance, or an exact global maximum. The live catalog can change concurrently. Samples are sparse and omit spans below 0.1 mm, so absence is not a proof of zero.

Among human and animal assets, 290 contact spans on 42 assets exceeded 0.1 mm. Ninety-one assets have nonempty respiratory motion; only those with contact spans are measured. Current volleyball and beach-volleyball assets use chest-wall and abdominal-wall leaf bones and produced no contact span above the threshold.

## Physically held supports

- Person on crutches: 52.90 mm at planted tips during three-point gait and 39.13 mm while resting on crutches.
- Dairy cow: 13.26 mm front hoof during grazing, 13.05 mm during cud chewing, 16.15 mm during walk stance, and 11.29 mm carpus during lying down.
- Seated guitarist: 11.23 mm left ground contact, 5.51 mm rung support, and 1.10 mm seat during chord change.
- Elderly person: cane tip 22.47 mm while resting on the cane.
- Shovel worker: blade tip 33.34 mm during idle breathing; jackhammer worker: chisel tip 20.26 mm during idle breathing. Broom tip 10.53 mm during idle breathing.
- Stroller: front wheels 39.89 mm while stopping to check the child. Sheep front hoof 16.67 mm during grazing.

These compare identical animation samples, so moving a support to a different position is caused by the respiratory contribution. Whether the base motion itself correctly holds support requires a separate baseline test. Measurements are 3D displacement magnitudes, not separately recorded vertical or horizontal components.

## Moving contacts

A contact span is not sufficient to infer a stationary world point: shovel digging, jackhammer breaking, gait, animal pouncing and skateboard pushing can intentionally move their contact. Their paired values establish a respiratory perturbation, not necessarily a failure of a stationary-contact constraint. For example, jackhammer break-and-rock yields 56.53 mm, digging yields 49.20 mm, and the worker's box-base during squat-lift yields 23.07 mm; assess those against their authored phase semantics before classifying a defect.

## Mechanism and representation

withRespiration in the evaluation module adds respiratory offsets to sampled clip offsets before solving the physical rig. The plant operation has already sampled the clip; a respiratory offset on an ancestor propagates to descendants, anchors and attached props. A torso rotation is amplified at a long descendant prop. Respiration state and thermal flow can remain intact when only motion targets change.

The existing schema already permits a geometry-bearing disjoint leaf bone: the live volleyball assets target chest-wall and abdominal-wall leaves, whose representation and volume shapes carry the visible motion while limb and support chains remain untouched. This is viable when geometry is separable into moving walls. Generic deforming connected meshes or skin would need an explicit visual deformation/binding representation; merely annotating an ordinary rig bone as visual without changing the evaluator would not prevent its physical descendants from moving. A blanket post-solve pin would also erase intended movement unless contact semantics distinguish held world support from moving contact.

## Top sampled spans

These include both held and trajectory contacts; the table reports anchor kind and support as authored.

| Asset | Clip | Anchor | Kind | Support | Span (s) | At (s) | 3D difference (mm) |
| --- | --- | --- | --- | --- | --- | ---: | ---: |
| worker-with-jackhammer | break-and-rock | chisel-tip | contact | contact | 0–4 | 3.250 | 56.53 |
| worker-with-jackhammer | hammering | chisel-tip | contact | contact | 0–1.2 | 0.975 | 53.79 |
| person-on-crutches | three-point-gait | tip-r | contact | contact | 0.68–1.8 | 1.030 | 52.90 |
| person-on-crutches | three-point-gait | tip-l | contact | contact | 0.68–1.8 | 1.030 | 52.90 |
| construction-worker-with-shovel | dig-cycle | blade-tip | contact | contact | 3.4–3.6 | 3.487 | 49.20 |
| construction-worker-with-shovel | dig-cycle | blade-tip | contact | contact | 0–1.9 | 1.125 | 46.44 |
| parent-with-stroller | stop-and-check-child | wheel-front-l | contact | contact | 0–8 | 1.500 | 39.89 |
| parent-with-stroller | stop-and-check-child | wheel-front-r | contact | contact | 0–8 | 1.500 | 39.89 |
| person-on-crutches | rest-on-crutches | tip-l | contact | contact | 0–6 | 1.125 | 39.13 |
| person-on-crutches | rest-on-crutches | tip-r | contact | contact | 0–6 | 1.125 | 39.13 |
| construction-worker-with-shovel | idle-breathing | blade-tip | contact | contact | 0–4 | 1.250 | 33.34 |
| parent-with-stroller | stop-and-check-child | wheel-rear-l | contact | contact | 0–8 | 1.500 | 31.03 |
| parent-with-stroller | stop-and-check-child | wheel-rear-r | contact | contact | 0–8 | 1.500 | 31.03 |
| goat | walk-cycle | contact-ff | contact | contact | 0.825–1.1 | 0.842 | 23.88 |
| parent-with-stroller | kerb-tilt-up | wheel-rear-l | contact | contact | 0–3 | 1.688 | 23.70 |
| parent-with-stroller | kerb-tilt-up | wheel-rear-r | contact | contact | 0–3 | 1.688 | 23.70 |
| worker-carrying-box | squat-lift | box-base | contact | contact | 0–0.7 | 0.656 | 23.07 |
| parent-with-stroller | kerb-tilt-up | wheel-front-l | contact | contact | 2.2–3 | 2.250 | 22.70 |
| parent-with-stroller | kerb-tilt-up | wheel-front-r | contact | contact | 2.2–3 | 2.250 | 22.70 |
| elderly-with-cane | rest-on-cane | cane-tip | contact | contact | 0–6 | 4.875 | 22.47 |
| goat | walk-cycle | contact-fn | contact | contact | 0.275–1.0087 | 0.688 | 21.87 |
| sheep | walk-cycle | contact-fn | contact | contact | 0.2875–1.0545 | 0.623 | 20.45 |
| tour-guide | turn-and-wave | contact-l | contact | contact | 0–6 | 5.625 | 20.40 |
| tour-guide | turn-and-wave | contact-r | contact | contact | 0–6 | 5.625 | 20.34 |
| worker-with-jackhammer | idle-breathing | chisel-tip | contact | contact | 0–5 | 1.562 | 20.26 |
| tour-guide | turn-and-wave | heel-r | contact | contact | 0–6 | 5.625 | 20.20 |
| tour-guide | turn-and-wave | heel-l | contact | contact | 0–6 | 5.625 | 20.18 |
| sheep | walk-cycle | contact-ff | contact | contact | 0.8625–1.15 | 0.880 | 20.10 |
| elderly-with-cane | cane-gait | cane-tip | contact | contact | 0–1.088 | 1.035 | 19.92 |
| red-fox | trot-cycle | contact-fn | contact | contact | 0.25–0.45 | 0.287 | 19.89 |
| red-fox | mousing-pounce | contact-ff | contact | contact | 2.2–3 | 2.950 | 19.87 |
| roe-deer | bound-cycle | contact-ff | contact | contact | 0.477–0.9 | 0.759 | 18.77 |
| roe-deer | bound-cycle | contact-fn | contact | contact | 0.45–0.9 | 0.759 | 18.56 |
| pig | walk-cycle | contact-fn | contact | contact | 0.25–0.917 | 0.459 | 17.49 |
| sheep | graze-cycle | contact-fn | contact | contact | 0–4 | 3.250 | 16.67 |

## Per-asset maximum sampled perturbation

The table includes moving contacts and must not be interpreted as a defect ranking. Kind and support are the actual authored anchor fields.

| Asset | Clip | Anchor | Kind | Support | Paired displacement (mm) |
| --- | --- | --- | --- | --- | ---: |
| worker-with-jackhammer | break-and-rock | chisel-tip | contact | contact | 56.53 |
| person-on-crutches | three-point-gait | tip-r | contact | contact | 52.90 |
| construction-worker-with-shovel | dig-cycle | blade-tip | contact | contact | 49.20 |
| parent-with-stroller | stop-and-check-child | wheel-front-l | contact | contact | 39.89 |
| goat | walk-cycle | contact-ff | contact | contact | 23.88 |
| worker-carrying-box | squat-lift | box-base | contact | contact | 23.07 |
| elderly-with-cane | rest-on-cane | cane-tip | contact | contact | 22.47 |
| sheep | walk-cycle | contact-fn | contact | contact | 20.45 |
| tour-guide | turn-and-wave | contact-l | contact | contact | 20.40 |
| red-fox | trot-cycle | contact-fn | contact | contact | 19.89 |
| roe-deer | bound-cycle | contact-ff | contact | contact | 18.77 |
| pig | walk-cycle | contact-fn | contact | contact | 17.49 |
| dairy-cow | walk-cycle | contact-fn | contact | contact | 16.15 |
| jogger | run-cycle | contact-r | contact | contact | 16.06 |
| horse | walk-cycle | contact-ff | contact | contact | 15.26 |
| person-with-umbrella | close-umbrella | contact-l | contact | contact | 14.81 |
| parent-with-child-on-shoulders | walk-with-child-on-shoulders | contact-r | contact | contact | 14.77 |
| presenter-at-flipchart | explaining | contact-l | contact | contact | 14.68 |
| tennis-player | forehand-swing | contact-l | contact | contact | 14.20 |
| parent-carrying-toddler | walk-carrying | contact-r | contact | contact | 13.95 |
| leaning-person | phone-call-idle | wall-shoulder | support | contact | 13.90 |
| person-hanging-laundry | hang-shirt | basket-base | contact | contact | 13.11 |
| hiker-with-trekking-poles | uphill-walk | pole-tip-l | contact | contact | 12.98 |
| basketball-player | dribble | contact-l | contact | contact | 11.72 |
| seated-guitarist | chord-change | contact-l | contact | contact | 11.23 |
| person-sweeping | idle-breathing | broom-tip | contact | contact | 10.53 |
| labrador-dog | walk-cycle | contact-ff | contact | contact | 9.35 |
| skateboarder | push-cycle | contact-r | contact | contact | 9.28 |
| sleeping-person | turn-over | head-pillow | support | contact | 8.95 |
| dancer | pirouette | contact-l | contact | contact | 8.49 |
| kneeling-gardener | dig-cycle | instep-l | contact | contact | 8.38 |
| photographer-with-camera | shutter-burst | contact-l | contact | contact | 8.15 |
| herring-gull | landing | contact-n | contact | contact | 6.76 |
| red-squirrel | climb | bark-hand-f | contact | contact | 5.35 |
| domestic-cat | walk-cycle | contact-ff | contact | contact | 4.96 |
| seated-office-worker | typing | palm-r | contact | contact | 4.39 |
| sunbather-on-towel | fanning-face | occiput | contact | contact | 3.68 |
| mallard-duck | waddle | contact-f | contact | contact | 3.32 |
| hedgehog | forage-walk | foot-fn | contact | contact | 2.90 |
| picnicker-sitting-on-ground | idle-breathing | ankle-l | contact | contact | 2.41 |
| seated-reader | lean-back | backrest | support | contact | 1.38 |
| elderly-person-knitting | check-and-fetch-yarn | backrest | support | contact | 1.32 |

Reproduce from repository root:

```sh
repo tools exec bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/NATURAL-MOTION-ACROSS-THE-STAFFAGE-CATALOG/breath-support-probe.ts'
```

The generated JSON is temporary; the probe source is retained.
