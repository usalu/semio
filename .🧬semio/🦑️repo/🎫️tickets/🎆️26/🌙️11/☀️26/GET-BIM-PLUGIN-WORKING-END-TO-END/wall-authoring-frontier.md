# House wall authoring frontier

Both retained IFC captures place the first wall authoring rows at #5134–5136: `DerivedRows` is `Pset_WallCommon.ThermalTransmittance`, followed by `Semio_Authoring` and its relation to wall #503. The first four walls each have this three-row pattern. Basement walls additionally carry a `Phase` label of `Existing`. `inspect-wall-authoring.py` inspects both exports.

The warm energy exporter emits the derived marker only after a resolved room energy envelope has a positively sized wall surface with available construction transmittance and the wall lacks an authored override. A wall type alone is insufficient. The attic room does not have authored conditions, but warm envelope generation continues while recording a missing-conditions issue.

A necessary partial proof is staged in `🗑️generated/ifc-wall-thermal-stack-proof.rs` (SHA-256 `9f39f57591ea4fae917a382c1030ca9e38f3b451ec55f2c4159f57bab2a8f6c3`). It validates a nonempty authored wall type layer stack and each referenced material conductivity under source scope with bytewise bounded scans. It does not certify the derived marker. Remaining work is an authenticated positive energy surface witness using the warm 0.002 m outward probe, 0.5 m sample ordering, obstacle precedence, room side and opening deduction, plus an authored-property absence check. The existing attic rectangular room and no-opening source proofs bound the candidate. No build or runtime fixture was run.

`🗑️generated/ifc-wall-no-thermal-override.rs` (SHA-256 `a0ba5594a1a1ce4175665ca924a5cade0f2b183e488285d003f80b318c4ee942`) separately scans the source property owner, common-set key and thermal-property key, one byte per turn, to prove no authored override. Both partial witnesses parsed with rustfmt. `verify-house-wall-authoring-frontier.py` passed on both historical IFC captures, checking eleven groups through #5173 including exact labels, nominal types, relations and matching GUIDs.

A complete first-wall-specific private candidate is now staged in `🗑️generated/house-paid-first-wall-derived-authoring-delta`, manifest SHA-256 `c9e8104f3f83411dd148bd60a8d311e33b38ca3a1a69f49b513697b70d2f243a`. It adds the thermal and override prerequisites, a positive paid room/wall probe witness, a typed writer receiver, and fixture row checks. `verify-first-wall-energy-witness.py` independently checks the central source-derived wall band and probe using Shapely; the joined paid Rust shape and runtime work budget have not been executed. All composed Rust files parsed with rustfmt.

The successor `🗑️generated/house-first-wall-new-phase-guard-delta` (manifest SHA-256 `e537377882052b0c6571290428333ffc282c9fec9ef003413542055b9dc6cc15`) adds a fail-closed New-phase check: other phases need an additional authored Phase property and cannot use the singleton marker group. The preceding manifest remains unchanged.

The successor `🗑️generated/house-paid-attic-wall-derived-authoring-delta` (manifest SHA-256 `c8e989db53563211e31dc8a9e84049203933ede6ff731f577896a393d875cd0e`) factors the first witness and publisher into source-ordered attic wall owners, with paid checks of earlier same-storey wall obstacles. The fixture targets #5134–5145. `verify-attic-wall-energy-witnesses.py` independently checks all four central source wall bands and earlier-band exclusion with Shapely; joined paid geometry and funded runtime remain untested.

The next basement group #5146–5149 belongs to curved wall ordinal 4, `w-b-bay` (#611), and carries Phase `Existing` followed by the thermal DerivedRows marker. The authored bay has no hosted openings; other basement walls do. The source-only stage `🗑️generated/house-paid-wall-phase-and-opening-census-source-delta` has manifest SHA-256 `ab73c04973f055575f6e8dc48af36e63705259b2f99d6100a3fe4972f76c756f`, and adds bounded, original-scope phase and exhaustive host-key census owners. The independent IFC oracle verifies both retained exports and the authored phase/census. No basement authoring group is claimed: a paid curved-room sample, flattened obstacle and far-probe winding witness is still needed.

The later private stage `🗑️generated/house-paid-curved-wall-energy-proof-delta` (manifest SHA-256 `c803e116ec19433622f18b57e9b227bdc814f77a56e4f2076da36e2228608f5e`) stages the source-bound room winding and ordered obstacle scanners, a curve-derived probe selector, and a fixture-connected Existing-phase/thermal/no-cut energy bridge. `verify-curved-room-winding.py` passed 512 Shapely differential samples for each retained IFC room and `verify-basement-bay-energy-probe.py` independently checked the candidate near/far geometry in both captures. A separate unpublished receiver draft publishes the ordered Phase and DerivedRows set only from the typed phase and energy proofs. These donors have not been compiled or run under the funded Rust fixture.

The successor `🗑️generated/house-paid-basement-bay-authoring-delta` (manifest SHA-256 `41590aacf7a339a7a01022fb25125ab0bb01e7fdba63e0f6347c4c237dbea28d`) stages the typed phase/energy-backed authoring receiver and fixture for #5146–5149. All four composed Rust sources parsed. Historical IFC rows, source phase/opening census, candidate near/far geometry and room winding were independently checked; the complete funded Rust fixture and compilation remain unverified.


## Basement walls with hosted openings

The private candidate based on canonical 1144 publishes wall ordinals 7–9, IFC rows #5158–5169. The staged manifest SHA-256 is 0d610d33214871d17db5cbc75d76b93a54f35ae6f9d3f81adddb73a9c67fb289. Its source-bound census borrows each authenticated hosted opening frame and requires the conservative sum of their heights to remain below the authenticated room height. Under the checked whole-height grade condition, every positive classified piece therefore retains positive area after the warm opening deductions. Existing surface, phase, thermal, and source-scope checks remain in force.

Independent IfcOpenShell checks covered both retained captures; Shapely checks covered the sampled near and far positions against the retained room geometry. Both staged Rust postimages parsed with rustfmt; formatting checks report differences. Compilation and paid fixture execution have not been run.


## Basement west wall

The private canonical 1152 candidate for wall ordinal 10 publishes rows #5170–5173; its manifest SHA-256 is 5a115dc0d0888158dc735e6444827b542c5a8af4bc21104a82a2f54d031f1bed. The sampled source room is the authenticated split room, and the general room-outline scanner preserves variant identity across turns. The existing opening-height census proves a positive opaque remainder.

The independent IfcOpenShell and Shapely oracle verify the sampled west-wall positions against both retained captures. All three staged Rust postimages parse with rustfmt. Compilation and paid fixture execution have not been performed.


## Ground bay continuation

Wall ordinal 11 is the New ground bay, product #706 and authoring rows #5174–5176. The typed Existing-to-New predecessor stage has manifest SHA-256 946af7666f3892e879f06fc425e1c2b1caa5745ca20bdc2e13445b2f90f53338. It requires the previous issued wall ordinal, product order, graph nonce, verified predecessor frontier, and graph tail. The postimage parses with rustfmt; compilation and fixture execution remain unverified.

The warm wall emitter merges adjacent classified facets before testing hosted frames, then subtracts the arithmetic sum of clipped frame rectangles. A proof must therefore authenticate the selected room boundary and wall classification, bound or reconstruct that merge, and bound the simultaneous hosted projected overlaps. A vertical band alone is insufficient because overlapping cuts are added. Three bay windows have total full frame area 4.32 square metres, requiring a proven merged length over 1.728 metres at 2.5 metres clear height. Independent IfcOpenShell inspection of both retained captures found 904 candidate bay edges with maximum individual length 0.993043 metres; this does not establish a bound on merged pieces.
