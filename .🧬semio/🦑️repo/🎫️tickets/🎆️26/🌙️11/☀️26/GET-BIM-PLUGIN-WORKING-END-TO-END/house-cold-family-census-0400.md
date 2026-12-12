# House Cold IFC Family Census At 04:00 UTC

Managed read-only receipt `20261211T035924055Z-65067-t0l2of` verified both sg input hashes. The shipped House asset (`739888a95a3e…`) contains 30 walls, 35 openings, 4 slabs, 2 roofs, 4 ceilings, 12 spaces, 3 zones, 4 area schemes, 1 beam, 1 column, 2 stairs, 4 railings, 1 ramp, 12 components, 1 MEP element and 2 wall sweeps. It also contains 5 dimensions, 4 tags, 1 text note, 1 leader and 11 space conditions. These are authored collection counts, not guaranteed emitted IFC products.

The separate wall-layout inference fixture (`6c75f399f845…`) has 7 walls, 5 storeys and 2 buildings; it has no authored opening, slab, roof, ceiling or space collections. Its parity result cannot stand in for the shipped House.

The sg staged `cold_ifc_refusal` still rejects walls first, followed by wall sweeps and openings among other families; sg's charged wall-shape and quantity work is not wired into the cold consumer. Even after flat-wall placement, the shipped model needs real source-bound opening/frame validity and elevation plus quantity/cut-union handoff for its 35 openings, including retained ownership and cancellation. The staged opening union and wall quantity cursors have independent geometry oracles but have not run in Rust or been consumed by mounted IFC. Removing a refusal before every later listed authored family has an equivalent real feed would permit incomplete output. A complete House cold path also requires the other nonempty families above and semantic parity; ordering here describes source refusal order, not a measured cost ranking.

No product source was changed and no build was started.
