# Underhand serve

The indoor and beach technique pages play an authored right-handed underhand serve on their respective player rigs. The right foot supports a 0.37 m left-foot step. The right arm swings behind the hip, passes below the shoulder and follows through toward the target. Each clip lasts 1.8 s. The ball leaves the left palm at 0.81 s, near 1.10 m, and meets the right hand at 0.99 s, at 0.975 m indoors and 0.988 m on sand. At the sampled preparation, step, backswing, strike and follow-through instants, the right sole stayed within 1 mm of the floor.

The ticket script `underhand.ts` solves the authored motion on each existing rig. It accounts for the rig's respiratory pelvic sway when planting the feet and uses the shared contract compiler to measure the ball anchors and pelvis path. The website's existing figure compiler bakes these clips with the rest of each player. Beach uses ball-centre anchors one radius above its palm-surface anchors.

A standalone serve now starts behind the end line with the ball on the release hand and plays the full recovery. The indoor underhand example uses 12.75 m/s within the catalog's 9–14 m/s range. The first sampled ball centre beyond the net is 3.386 m indoors and 2.885 m on sand. Both examples land in the opposite court. The beach pokey also uses its existing knuckle-contact clip. The indoor rig now has an authored knuckle-contact clip as described in [Indoor pokey](INDOOR-POKEY.md).

## Verification

The NumPy clip oracle failed for both missing serves before authoring, then passed. Both player documents passed their staffage JSON schema with Ajv. The fresh clip contract, content and rally Vitest suites passed. The technique timeline test covered all entries and checked the underhand pose, held ball at time zero, legal service zone, net clearance and catalog launch speed. Two separate double-block scenarios were under active development during this run.

The rally fixture's `indoor-4` case selects the underhand serve. Regenerating its dump changed only that case among the five stored cases, confirmed by hashes of the complete per-case JSON. The independent NumPy/Shapely rally oracle regenerated the expected values and reported the fixture up to date. The earlier limitation recorded in `TECHNIQUE-ENTRY.md` is resolved.
