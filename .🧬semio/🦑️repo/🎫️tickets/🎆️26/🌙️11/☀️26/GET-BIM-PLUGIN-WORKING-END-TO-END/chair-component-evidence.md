# Chair component evidence

The next family after Master Bed is fam-chair (Furniture): #2195–2197 authoring properties, #2198 property set, and #2199 IFCFURNITURETYPE with two NOTDEFINED enums. It has nine source parameters and six visible cuboids in source solid-ID order. The first and third chairs override seat_height to 0.47 m; the second and fourth use 0.45 m.

| Component | Source ordinal | Mesh | Shape | Point / axis / placement | Furniture | Overrides and relation |
| --- | ---: | --- | --- | --- | ---: | --- |
| cmp-chair-1 | 3 | #2200–2201 | #2202–2203 | #2204–2206 | #2207 | #2208–2210 |
| cmp-chair-2 | 4 | #2211–2212 | #2213–2214 | #2215–2217 | #2218 | none |
| cmp-chair-3 | 5 | #2219–2220 | #2221–2222 | #2223–2225 | #2226 | #2227–2229 |
| cmp-chair-4 | 6 | #2230–2231 | #2232–2233 | #2234–2236 | #2237 | none |

Every mesh has 42 ordered points and 72 faces. The source placements are (5.3, 5.2, 0), (6.0, 5.2, 0), (5.75, 6.85, 0), and (6.45, 6.85, 0); the first two have zero yaw, the latter two π. All are unhosted, unmirrored and on st-ground. Axis rows reuse the existing up direction #522 and direction #973 for the first two or #936 for the latter two; all placement rows use #488.

The independently authored verify-chair-components.mjs evaluates source formulas and overrides, generates cap/side triangles and shared welding, and matched all four ordered point lists within 1e-9 and all face indices in both retained IFC witnesses. It does not execute the Rust candidate.

The existing bounded cuboid evaluator supports eight parameters and resolves only earlier names. Chair requires nine and forward references: leg_height depends on seat_height and plank, leg_x on seat_width and leg, and leg_y on seat_depth and leg. A paid dependency probe was staged separately, but a topological scheduler, cycle handling and integrated source test remain. A private delta stages source-bound free placement and generalized hosted/free weld input; its Rust files passed syntax parsing only.

A standalone private dependency scheduler and bytewise probe now bind snapshot custody and admit selected source parameter/override ordinals. They expose durable parameter offers, a ready mask, acknowledgement, and a no-progress cycle refusal. A separate JavaScript inspection of the actual Chair 1 formulas produced the order back_height, leg, plank, seat_depth, seat_height, seat_width, leg_height, leg_x, leg_y. This checks source dependencies, not Rust execution; a source-scoped complete-selection proof and evaluator integration remain required.

A private exact-cut evaluator delta now wires the scoped dependency scheduler into parameter evaluation, expands the bounded environment to 16, and publishes values in their source slots before acknowledging scheduler offers. A separate Chair 1 fixture fragment exercises the six source-evaluated cuboids and 42/72 weld under a 64-unit turn budget. Both the delta and fragment were syntax parsed; neither has been typechecked or executed.

A private lower writer delta stages the next distinct furniture family transition after the sealed Master Bed, comparing family keys bytewise. A private upper delta and fixture splice extend the frontier through Chair 1 occurrence #2207 while retaining its receipts for the override continuation. Both deltas and the fixture fragment passed syntax parsing; none was typechecked or executed.

A private exact-cut delta extends the override receipt for a single source-authenticated seat_height row and changes the same-family predecessor check to use the donor's actual originating component ordinal. A separate fixture splice asserts Chair 1 relation #2210 and Chair 2 through occurrence #2218, retaining predecessor receipts through the handoff. Independent full-row/GUID comparison matched #2208–2210 and #2218 in both captures. Delta and splice are syntax-only, with no Rust typecheck or execution.

A private exact-cut chain delta adds a source-inventory-scanned no-override receipt and a same-family successor proof with explicit no-override or override predecessors. It allows Chair 2→3 to follow #2218 directly and Chair 3→4 to follow #2229, while retaining the original Chair type identity. A separate fixture fragment covers Chair 3 and 4 through #2237 and checks Chair 4 has no authored overrides. Delta and fragment passed syntax parsing only; mounted-budget liveness and Rust execution remain unverified.
