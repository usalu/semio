# Next capture: module impact, and why mutation-derive units do not offload (27 Dec, reading only)

## 1. Does release27 (21:00) change an interface between modules, compared with 7bc6452f715a?

Read from a file diff of the two trees (tests and fixtures excluded).

- Value retirement (frontier, frontier core, queue): behaviour inside each component only (a step shrinks its slice to what the grant can release). No type that crosses a module boundary changes. It is a bottom crate, so nearly every unit recompiles.
- `APP_CHANNEL_VERSION` stays 27.
- Channel codec: one added command `CopyDocumentArchive` (tag 52). Additive; a module built before cannot decode it, so it matters only for a module the host sends it to (document import into a new identity).
- Flow bridge: one added optional output field `disabled` (node disable). Flow host, neural engine and flow model change behaviour.
- Flow scene pages: page counters may arrive as whole floats (guest side accepts more).

Conclusion: no existing wire format, channel number or descriptor is changed in a way that stops old extension modules working beside a new `procedural`. The 26 Dec modules of flow, list, primitive, text, logic, dictionary, bim, playbook can stay for the first testable site. Not proven at runtime. brep, draw and math need the rebuild anyway (second-evaluate refusal). An old flow module would lack node disable and refuse a copy-archive command.

## 2. "not-portable" declines

Source: `x/offload.jsonl` since 12:00 and `offload/🗺️paths/🟦️.ts` (`planOffloadV1`).

- 445 declines with "mutation derive ... reads workspace files that no compile of this unit has recorded yet", 219 distinct crates (stdio and procedural mutation, schema and editor crates), spread over four closed-workspace roots `.cache/w/<hash>`. Only one of those crates was offloaded later.
- Rule (line 314): a unit with a mutation derive offloads only when its earlier dependency file or input manifest lists `<root>/🧰️framework/.../dsl/✨️derive/🔣️mutation-authority.json`. A new capture or lane has a new root and none of these records, so every such unit compiles locally on its first build, which is the build that matters.
- The derive reads a predictable set: the locator above, the descriptor `🔣️.json` files of the unit's `🧬️mutations` collection, and metadata of the path components between (`🔖️mutation-source-authority/🦀️.rs`, `mutation_source_authority`).

Clean fix (suggestion, not tried): let the planner derive that read set itself (it already finds the root and ships `deriveMarkersV1`): when the locator exists at the root and the collection lies inside the shipped tree, add locator and descriptors to the shipped inputs instead of declining. Alternative: keep the recorded read set in the shared input manifest under root-relative names, so it carries across captures. Either needs the existing offload tests plus one law "first compile of a fresh root offloads and yields the same bytes".

## 3. Check before building the fix: it cannot move the 219 crates

- A component build sets `SEMIO_COMPILER_RESOURCE_ROOT`; the DSL derive tracks it (`proc_macro::tracked::env_var`), so a unit whose derive records reads is marked observing. `unit-cache/📜️script.ts` discards a remote result of an observing unit (`offer:observes-compiler-resources`) and never stores it. Offloading such a unit would ship it, throw the result away and compile it again here.
- Of the 219 declined crates, per the lane event logs `u/x/*.jsonl`: 140 were skipped at publication as observing, 74 were published (not observing), 5 show neither.
- Upper bound of the planner change is therefore 74 units, small ones (example `semio_s_artifact_stdio_stl_schema`: 4.4 s wall here). Their dependency lists never name the locator, so today they are declined on every compile, not only on the first.
- Not explained: why `stl_schema`, which derives `dsl::Mutations` / `dsl::MutationLeaf`, is not observing while 140 others are. This has to be understood before any change.
- Moving the 140 would need remote observation records to be returned with the outputs and re-rooted to the requester's paths: a change to offload and unit cache, much larger than the planner.

How one real unit would prove a planner change: in a fresh capture, offload `semio_s_artifact_stdio_stl_schema` once with the changed planner from a copy of the tooling, compile the same unit locally with the same flags, compare rlib/rmeta digests, then change one descriptor and require a different key and a recompile.
