# 🌱️ Container default takes missing fields from the struct's `Default`

Status: **on hold at the request of the graph rewriting session until the rewrite.semio-tech.com build is exported. Fix prepared, not landed; no test has run yet; the new tests are written but not mounted.**

To resume: `register.py on`, run both tests on the unchanged sources, then `land.sh`. `patch.py` holds the edits and works on the scratch folder of the session that wrote it. All three scripts are removed once the fix has landed.

## Fault

`#[value(default)]` on a struct filled a missing field with the default of the field's *type* (0, false, empty text). serde's container default takes the field from the struct's own `Default`. Three decoders had the fault:

| Path | Where |
|---|---|
| plain `from_value` | `✨️derive/⚙️expansion/🦀️.rs` |
| controlled `from_value_controlled` | `✨️derive/⚙️expansion/🎚️controlled-output/🦀️.rs` |
| native receiving | `✨️derive/🛬️receive/🦀️.rs`, `🛬️decode/🧳️owned/🏗️record-machine/🦀️.rs` |

The factory, canonical, projection, equality, borrow and retained-clone expansions do not read field defaults.

## Scope (static scan, 24 Dec 2026)

- 641 structs carry the container attribute. 568 derive `Default`; 65 have a hand-written one (63 names).
- The other 8 are scan artefacts or test types.
- 24 of the 65 also use native receiving.
- No enum carries the attribute, and no hand-written `Default` decodes a value, so the fix cannot recurse.

## Design

- **Plain and controlled:** the struct's `Default` is built once, at the first missing field. Each missing field is moved out of it; the rest retires through `retire_decoded`. A complete value never builds it.
- **Precedence is serde's:** `required`, then the field's own default, then the container. Skipped fields also take the container default.
- **Budget:** `FromValue::owned_heap_bytes` measures a default, and `admit_default_controlled` charges it before the parent takes it. An owner that cannot measure itself is refused, never replaced by a zero.
- **Limit of the budget:** the default is built before it is charged, so a decode can briefly exceed its ceiling by the size of that constant.
- **Native receiving:** one static copy of the struct's default is kept, and only the missing field is cloned, in a step that quotes exactly that clone's heap.
- `#[value(default)]` on an enum is now a compile error, as in serde.

## Language twins

13 affected types have a TypeScript or JSON schema twin that states defaults (lowpoly, energy, shooting material, remodeling parameters). All agree with Rust. 50 have none under the same name. No fixture expecting a zero for a missing field was found; that search was targeted, not exhaustive.

## Tests

- `✨️derive/🧪️tests/🌱️container-default` with a JSON fixture, serde as oracle: plain and controlled.
- `🛬️decode/🧳️owned/🧪️tests/🌱️container-default`: native receiving, serde as oracle.
- Samples: `WorldSunConfig`, `DagConfig`, the nine remodeling parameter types.

## Results

Pending.
