# Outcome Playback

The preview now ends at the serve contact for an unspecified outcome or a dug outcome, and at the landing for a fixed outcome. The decided timeline resumes at that exact boundary. Decision buttons wait for the boundary, so an early click cannot skip the preview or decisive action. English and German prompts describe the preview rather than claiming that an undecided rally has ended. The event-sourced command, replay, undo, share link, and persistence format remain unchanged.

The production choreography was compared directly at the splice for both winners, both serving orientations, indoor and beach, and every legal outcome. Ball and all player positions match within 1 mm; an independent linear calculation over the production player tracks also checks the player positions. The tests verify the selected attack follows the boundary, a dug rally continues into its counterattack, and side-out rotation captions follow the landing. The default kill and blocked timelines already differ by 0.743 m in a player's position at reception for indoor S1 while receiving. At the dig, the two dug winners differ by 0.396 m, so neither later point is a continuous general splice. Explicit fixed outcomes remain visible in full before their landing boundary.

Verification: the site match suite passed 27 tests (including the existing numpy-scored match oracle) using the native Vitest fallback; the focused production timeline comparisons passed again after adding the independent track calculation. Site TypeScript typecheck passed. `repo run @teaching/volleyball-site:test` was cancelled after the capacity queue remained blocked; the fallback was authorized for fleet stalls.

## Integrated Choreography Coverage

The existing choreography scenarios now assert the actual preview ends at serve contact for all 16 setups. They build the committed rally and retain the original greater-than-three-second landing check, validate its timeline, check movement from serve to attack, and require reception, set, attack and point captions. The language-neutral feature describes both phases. The full isolated choreography suite passed all 50 tests, including the concurrent technique demonstrations; site TypeScript typecheck passed. Native fallback was used because the repo fleet capacity queue had previously stalled.

## Causal Prefix Continuity

A candidate lane solver exposed a 6.914 mm position jump for home OPP at the 2.24 s serve contact in indoor S1 while receiving: its preview position was (−1.183992, −3.798301), versus (−1.177134, −3.797427) in the chosen kill. The ready-stance phase also differed by 0.250 s. The solver's 1.65 s correction span could propagate future, outcome-specific lane adjustments backward across the decision boundary. The movement owner corrected the causal prefix at its source, retaining clearance.

The site continuity test now checks exact ball and player positions, facing, clip, mirror and clip phase at the start, halfway to serve, 0.1 s before serve, serve contact, and the splice across indoor and beach, both serving sides and all legal outcomes. Independent root-track interpolation also requires exact equality. After the source fix the full match suite passed 27 tests; the focused continuity test passed again under exact equality. The language-neutral scenario specifies the same invariant.
