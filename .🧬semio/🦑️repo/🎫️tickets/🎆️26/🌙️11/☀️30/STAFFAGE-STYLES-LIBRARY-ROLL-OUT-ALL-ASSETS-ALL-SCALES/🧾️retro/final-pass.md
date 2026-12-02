# Retro final fix pass

All 81 chunk reviews are complete. The catalog scan found 382 assets, 1,444 authored drawing scales and 1,528 authored volume scales. Five catalog assets changed in this pass. Their schemas passed AJV.

| Asset | Changes and visual inspection | Largest 3D-to-2D silhouette difference |
|---|---|---:|
| Doctor with clipboard | Ocher hands separate from the cream coat at all four scales. At 1:200 and 1:500 shorter sleeve ends reveal separate skin on the two hand bones. Reviewed reading, writing and the read-and-note clip. | 0.3% |
| Dancer | Ocher arms and legs stay visible against paper in arabesque, relevé and the pirouette clip. Checked both the projected drawings and the unlit body. | 0.1% |
| Jogger | Ocher limbs remain distinct from the teal shirt and orange shorts during initial contact, flight and the run cycle. | 0.0% at reporting precision |
| City car | Closed wheel wells cut through the lower flanks at 1:50, 1:100 and 1:200. The smaller 1:500 drawing retains its simplified body. Both front and rear cutouts have 70 mm radial clearance and 79 mm between the tyre inner face and recessed liner. Each directed edge of the amended mesh has exactly one reverse twin, and the enclosed signed volume is positive. Reviewed parked, bonnet-open, hatch-open and park-and-open-hatch. | 1.6% |
| Plate heat exchanger | At 1:500 the teal flap is a single uninterrupted field, and both visible rust collars retain a teal centre across full and bypass. Their backing sits outside the cabinet face and 58 mm behind the collars. Verified the three larger drawing scales and the 1:500 volume. | 0.0% at reporting precision |

The depth-buffered axonometric proof resolves each pixel against the visible triangle and supersamples its edges. A crossing-triangle check produced identical images in either draw order. The old triangle sorting had introduced the apparent wedges at the flap. The new views also exposed the recessed collar backing, which was corrected in the asset. The 1:500 exchanger rest bounds match its reference to less than 0.001%.

The unlit spot checks at 1:50 and 1:500 measured maximum rest-envelope differences of 3.30% for the doctor, 5.05% for the dancer and 7.08% for the jogger. The city car at 1:50 measured 2.14%. These are bounds against the realistic volume. The table measures the separate agreement between the styled drawing and its styled volume.

All three Retro fix-list findings are resolved on the reviewed poses and scales.

## Independent catalog checks

- The exact coverage gate passed all 382 assets and all 81 reviewed chunks, with 1,444 eligible drawing scales and 1,528 volume scales.
- The full style checker passed all 382 Retro rendition files and the 382-row catalog manifest.
- The full volume checker passed all 382 Retro rendition files.
