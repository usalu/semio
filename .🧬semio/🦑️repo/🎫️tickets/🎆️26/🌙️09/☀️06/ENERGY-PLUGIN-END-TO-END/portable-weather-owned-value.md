# Portable weather owned value

Added a standalone PortableWeather source/link pair in the Energy snapshot domain. Its text is PagedUtf8 with an 8 MiB cumulative byte bound, and SealedPortableWeather seals the pair as one authority. The schema references the existing ArtifactLink schema. The aggregate, mutation, chooser, Pack projection and persistence are not yet wired to this value. The value itself does not validate that source bytes correspond to the referenced checkpoint.

The neutral fixture includes Unicode EPW lexical fields and a checkpoint pin. The Bun law checks JSON round-trip and uses d3-dsv as an independent CSV parser. Repo run 20261228T025757634Z-32905-zoxso4 passed (1 test, 5 assertions). The added Rust native receiving and retirement law has not been compiled or run: no heavy native jobs were started during the direct release.

Changed snapshot/🌧️portable-weather/{🔣️.json,🧪️.json,🟦️.test.ts,🦀️.rs,🧪️.rs}, snapshot/🦀️.rs and snapshot/🧪️tests/🦀️.rs.

## Exact pin eligibility

The fixture now uses s.stdio.epw / energyplus / *. The schema and PortableWeather::is_capture_eligible require the weather role, that exact dialect, and checkpoint or snapshot pin; head is refused by the eligibility seam. The typed owner can still be received independently of that predicate: the future publication/binding lane must call it before committing. Current chooser emits Head and is not converted here. The schema composes the framework ArtifactLink schema with these constraints. Bun repo run 20261228T030108201Z-42417-294ls1 passed 1 test / 8 assertions, including AJV independent validation of the added schema constraints and D3 lexical parsing. Native law covers checkpoint, snapshot, head and wrong dialect but has not been compiled or run. LinkPin variants and field access were checked against the framework link schema source and existing live uses. No native build was started.

## Selection identity and aggregate boundary

The selection eligibility now rejects an empty artifact ID, an empty checkpoint ID, and an empty snapshot hash or media type, matching the native root-link mutation admission contract. The portable-weather schema and neutral fixture encode these cases. AJV and D3 passed all 12 assertions in run `20261228T035031760Z-73840-bkjckf`. Matching Rust cases were added to the retained-owner law. Both Rust files parsed with tree-sitter in `20261228T035113745Z-75963-p1i9u2`. The native test remains uncompiled and unrun.

The active authored document still has one `weather_link` field and no portable source. Its root, direct carrier and borrowed Pack projection, genesis, sparse native and reference diffs, and mutation registrations all need one coherent change before source ownership can be published. There are 63 Energy Rust source matches for `EnergyModelSnapshot {`, including reference and native constructors. An additional constraint is that the current root Pack projection accepts a canonical native text only when it has zero or one chunk. An 8 MiB portable source can have many chunks. The existing `FieldProjectionView::intrinsic_paged_text` can lend `PagedUtf8` without flattening, but the root needs to route its actual source field to that projection. The new eligibility check alone neither installs the source nor establishes a matching link and EPW body. No aggregate or export behavior is claimed.
