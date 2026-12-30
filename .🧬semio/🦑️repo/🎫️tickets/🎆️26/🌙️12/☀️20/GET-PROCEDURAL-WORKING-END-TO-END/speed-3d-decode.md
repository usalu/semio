# 📦️ Do 4 to 8 MiB extension replies pass the generation3d decoder?

**No. Both kinds are refused, and meshes are refused far below 4 MiB.** Read only: nothing was built or run, and every size is computed.

## The limit

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/📦️completed/🦀️.rs` (crate `semio_plugin_reactor_receiving_completed`):

- `:29` `MAXIMUM = GUEST_HOST_ANSWER_CEILING_BYTES` = 8,388,608.
- `:80-81` `MAXIMUM` is used as `max_total_alloc`, `max_segment_len`, the other Pack limits, and the `maximum` of `RetainedIntrinsicBody::new`.

No stack B patch changes this decoder.

## What is charged (`🧰️framework/🔨️modules/🎒️pack/🌱️intrinsic/🎮️retained/🦀️.rs`)

One cumulative `admitted` counter (`:60`), never credited back during the decode:

- the input buffer capacity, which is the whole reply;
- the parser's own allocations (symbol table and value stack);
- the frame stack (129 frames, a few KiB);
- the capacity of every `String` and `Bytes`, object keys included;
- every list: count × `size_of::<DslValue>()`;
- every map: count × `size_of::<(String, DslValue)>()`.

Numbers own no heap, but each takes one `DslValue` slot (16 B on wasm32; derived from the enum, not measured). Each single list or string must also fit `max_segment_len`, so a list of more than 524,288 elements is refused on its own.

Strings over 128 B that occur once stay inline in the Pack, so there is no symbol-table copy of the file (`🛫️encode/🦀️.rs`, `Symbols::finish`).

## Largest reply that passes

**(b) STEP / GLB (`exportShapesResolve`, stack B only).** The reply is `{data, binary, format}`, so the charge is about 2 × `data` (input plus `String`).

- Largest reply ≈ **4.1-4.19 MB**.
- STEP text ≈ 4.1 MB.
- Binary GLB ≈ **3.1 MB** (base64).

**(a) Tessellation (live and stack B).** Wire sizes are from `handle-ownership-3d.md`. The charge per triangle is the wire bytes plus 16 B per number. Surface only, so these are upper bounds:

| Mesh | Numbers / triangle | Charged B / triangle | Triangles that pass | Reply size then |
|---|---|---|---|---|
| Smooth, with `vertexIds` | 7.5 | 164 | ≈ 51,000 | ≈ 2.25 MB |
| Planar quad faces | 18 | 423 | ≈ 19,800 | ≈ 2.7 MB |
| Unshared triangles | 25 | 595 | ≈ 14,000 | ≈ 2.7 MB |

200k triangles (≈ 8.8 MB) is refused twice: by the 8 MiB answer cap, and by this decoder.

## Fix

Add one constant in the file above and leave `MAXIMUM` as it is:

```rust
const MAXIMUM_DECODED_BYTES: usize = 4 * MAXIMUM; // 33_554_432
```

Use it at `:80-81` for `max_total_alloc`, `max_segment_len` and the `RetainedIntrinsicBody::new` maximum. Owner: `semio_plugin_reactor_receiving_completed`.

- Do not raise `GUEST_HOST_ANSWER_CEILING_BYTES` (`⏱️trace/🧮️memory/🦀️.rs:67`). That also moves the wire cap, the command bound and the export cap.
- Raising only `max_total_alloc` is not enough: the segment check would still refuse the index list of a large mesh (600,000 × 16 B).
- 4 × covers the mesh and export shapes above (2 × to 3.7 ×). A contrived reply of only tiny integers could need about 9 ×.

## What could refuse next

| Bound | Verdict |
|---|---|
| Extension answer cap, 8 MiB (exports 8 MiB − 64 KiB) | Stays. 200k triangles still does not fit; that needs a paged mesh. |
| Assembled partial pages (`📮️requests/🦀️.rs:384`) | Same 8 MiB. No new refusal. |
| Preview command wire (`response_wire::MAXIMUM_WIRE_BYTES` = `COMMAND_MAXIMUM_BYTES` = 8 MiB) | The command is about the reply plus its fields. Only replies within about 1 KiB of the cap would fail. |
| `exportShapesResolve` command | After 308 the route admits 8 MiB (`ONE_REQUEST_COMMAND_BYTES`). The response action appears to dispatch directly, not through the preview wire. |
| Store limits | Not on either path as read: the preview mesh is session state, and export is `HostOnly`. |
| Guest memory (512 MiB) | 32 MiB of decode fits in an otherwise healthy guest. |

## Certain and guessed

**Certain from the source:** the constant, where it is used, what the materializer charges, and that 4 to 8 MiB replies exceed it (the input plus one copy of a 4.2 MB string is already over).

**Estimated:** triangle counts and byte thresholds (16 B `DslValue`, the wire sizes above, parser overhead of a few KiB to perhaps 128 KiB).

**Not traced:**

- The per-turn `maximum_capacity_bytes` grant of the response turn. The decoder asks for one whole list or string per allocation (up to about 10 MB). A smaller grant would stall the decode, not refuse it.
- Encoder budgets for the preview command.
- `MeshCanonicalDecoder` (no byte constant seen).
- The download effect carrying a file of several MB out of the guest.

## Seen on the way, not verified

Native and MCP hosts run `settle_extension_answer`, which reads the reply as UTF-8 JSON (`🎠️kernel/🔀️extension-routing/🦀️.rs`, `Ok` arm). The brep extension answers binary Pack for `tessellate`, and for `exportShapes` in stack B. As read, those hosts would fail such replies with `extension.invoke-failed`. The browser passes the bytes through. Check this before relying on either kind outside the browser.
