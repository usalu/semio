# Posed Athlete Clearance

Nine complete rally and recovery timelines had **zero inter-player mesh-surface intersections across 8,390 snapshots**. A separate 60 Hz check covered **16 beach side switches and 14,624 post-point snapshots** across both net heights, both beach rotations, both opening servers and kill/dug outcomes. No athlete mesh intersected another athlete or either rendered net post during those switches. The two sample sets overlap.

| Case | Example time (s) | Closest roots (m) | Minimum core gap (m) | Minimum foot-related gap (m) | Full timeline samples |
| --- | ---: | ---: | ---: | ---: | ---: |
| Indoor men, R3, us serving, dug | 7.633 | 0.900 | 0.470 | 0.583 | 1,041 |
| Indoor men, R3, them serving, kill | 5.197 | 1.294 | 0.574 | 0.638 | 850 |
| Beach men, R1, seventh point, kill | 13.384 | 1.059 | 0.644 | 0.742 | 1,304 |
| Indoor men, R3 vs R5, us serving, dug | 8.367 | 1.632 | 1.093 | 1.201 | 1,043 |
| Indoor women, R5 vs R2, us serving, dug | 7.754 | 1.100 | 0.434 | 0.419 | 946 |
| Indoor men, R1 vs R3, us serving, kill | 4.933 | 0.961 | 0.345 | 0.606 | 786 |
| Indoor men, R1 vs R2, them serving, error | 4.900 | 0.981 | 0.387 | 0.471 | 773 |
| Indoor men, R6 vs R1, them serving, kill | 6.775 | 1.050 | 0.550 | 0.461 | 833 |
| Indoor women, R2 vs R1, us serving, kill | 5.600 | 0.729 | 0.219 | 0.326 | 814 |

Distances are instantaneous court-space measurements at the specified time. Each column gives its own minimum across nearby actor pairs. Core comprises the modeled chest and pelvis surfaces. Foot-related gaps include comparisons of foot and toe geometry against the other player's core, feet and toes. Each gap is a conservative lower bound from separating planes between posed mesh boxes. The intersection count additionally covers the head, neck, arms, hands and legs.

## What changed in the sampled contacts

- **Indoor double block.** At 0.56 m root spacing, the adjacent blockers' upper arms and forearms intersected over multiple frames. Shoes, shins and thighs also intersected during landing. The first handoff from the block into lateral movement brought one player's hand through the other player's chest. In a frozen-pose experiment, widening the pair along the original root separation vector left three intersecting frames at 0.92 m and cleared every sampled frame from 0.93 m to 1.06 m. A 0.80 m floor with a 0.20 m net-depth stagger in either direction also cleared the sampled sequence. The implemented 1.05 m same-line target cleared the original block and the additional rotation examples.
- **Beach side switch.** The previous 0.78 m route allowed a player's hands to intersect a teammate's chest and pelvis while shuffling back into position. A frozen-pose test of the affected pair still found contacts at 0.84 m and cleared every sampled frame at 0.90 m. The revised path measured 1.059 m at its closest sampled approach.
- **Beach net posts.** On the earlier route three athletes intersected the baked post mesh. Away P1 and home P2 crossed a post with their torsos near 12 s. Home P1 crossed a post with the head, chest, pelvis and shoes near 15 s. The outboard turns cleared the post triangles on every beach switch. For body boxes level with the post and at its depth within one second of crossing the net plane, the smallest lateral gap from the outside edge of the actual post box was 0.743 m.
- **Setter workspace.** Widening the block exposed a second crossing when the middle retreated past the setter. In the men’s R3 vs R5 sequence, the setter's hand and forearm intersected the middle's head and neck between 8.70 and 9.00 s at about 0.92 m root spacing. The revised action-specific spacing cleared the entire 7.567–9.167 s window.
- **Grounded opponents.** In the men’s R3 kill, six post-point frames showed opposing hands or forearms intersecting across the net at 1.16–1.18 m root spacing. A 1.32 m floor along the original separation direction cleared this pair. The revised post-point paths cleared the entire 14.15 s timeline.
- **Live blocking workspace.** In the men’s R6 vs R1 kill, the grounded home setter intersected the away middle blocker with the upper arm and forearm between 6.733 and 6.817 s. A frozen-pose 0.30 m retreat from the net cleared all affected frames. Giving the blocker space while keeping the jump anchored cleared all 833 samples in this timeline.
- **Ground graphics.** The renderer draws the selected ring with an outer radius of 0.92 m, related rings at 0.80 m, and indoor ground shadows at 0.62 m for grounded athletes. These can overlap on the floor while body meshes have positive clearance. Camera projection can also put players in front of one another. The checks measure the underlying world geometry.

## Reproduction and limits

Run the adjacent `posed-clearance.ts` script from the repository root using the installed `jiti` runtime. Use `--full` for the nine full timelines and `POSED_DISCIPLINE=beach` with `--switches` for the sixteen post-point beach transitions. Each emits one JSON record for the example time and one for the full sampled interval per case. It rebuilds each match using the same seeds and choices as `court-clearance.ts`, samples the render timeline, and bakes the production-scale staffage player with the standard mesh quality. It calls Scene3d's own clip selection, mirroring, crossfade, placement and pose functions, groups the rendered rigid triangles by bone, and sends candidate overlapping boxes to the independent `three-mesh-bvh` triangle intersection implementation. The optional `--trials` repeats the focused pair at different root spacings with the original clips and facing held fixed. The box projections use transformed edge directions, so blended matrices do not need to be orthogonal.

The result covers the sampled instants, configured player meshes, and static post meshes during beach transitions. Continuous mesh clearance between sample times, ball or net-fabric contact, and complete enclosure without a surface crossing are outside the triangle test. The broader continuous root-path audit is recorded separately.
