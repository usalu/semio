# 📏️ Extension replies of 4 to 8 MiB (stack C)

Read on 23 December, nothing compiled or run. Patch: `07-extension-reply-size.patch` (stack C, not applied; `sh generation3d-next/apply-c.sh --check` passes on top of stack B, nothing compiled or run). Sections 1 to 4 describe the tree before the patch.

## 1. The decoder limit: confirmed

`🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/📦️completed/🦀️.rs`: `MAXIMUM = GUEST_HOST_ANSWER_CEILING_BYTES` (8 MiB) is the Pack reader's `max_file_len`, `max_segment_len`, `max_symbols`, `max_items`, `max_total_alloc` and the materializer's `maximum`. The materializer counts one cumulative sum that starts at the input's capacity and is never credited (`🎒️pack/🌱️intrinsic/🎮️retained`, `admit`), so a reply of one 4 MiB text already needs more than 8 MiB. The decoded maximum should follow from the answer cap:

```rust
const DECODE_EXPANSION: usize = 4;
const MAXIMUM_DECODED_BYTES: usize = DECODE_EXPANSION * MAXIMUM;
```

used for `max_total_alloc`, `max_segment_len` and `RetainedIntrinsicBody::new`; `max_file_len` stays `MAXIMUM`.

## 2. Does the turn's grant carry it? Not established

Each backing (one string, one list) is born in one step, and `permits` requires `grant.maximum_capacity_bytes >= demand.capacity_bytes`. A step that asks for more than any turn grants is never refused: the decode waits for ever. So a single list of several MB needs a per-turn capacity grant of that size, or the reply must be decoded in pieces. The hosts' turn grants in the TypeScript sources range from 64 KiB to 16 MiB; which one reaches this turn through the runtime's mounted owner policy was not traced. `limits_releasable_within` additionally narrows `max_segment_len` by the release grant.

Decoding already runs over several turns; what cannot be split is one backing. The right form: (a) a named ceiling for one backing that every host's response turn grants, and (b) a refusal, with the reason, when the decoder's next demand exceeds that ceiling, instead of waiting. Replies larger than one backing allows need paged values (chunked lists), which is the same work the paged mesh needs.

## 3. Native and MCP hosts and binary replies: confirmed by reading

`settle_extension_answer` (`🧰️framework/🔨️modules/🎠️kernel/🔀️extension-routing`) does `String::from_utf8` and a JSON parse on every `Ok` answer and returns `String`; the MCP router then converts that text with `json_to_pack`. A binary Pack answer (brep `tessellate`, `exportShapes` in stack B) therefore ends as `extension.invoke-failed`. Repair: return the answer bytes, pass a Pack through untouched and convert only JSON. It changes the signature and both hosts. Owners: kernel routing (framework), wgpu `ProgramBridge` (renderer), MCP router (mcp); brep's format is the 3D session's. The browser passes bytes through.

## 4. Refusals reaching the user

A decode refusal goes to phase 250 and becomes a turn failure; the stall of section 2 reaches nobody, which is the case to close first. The host-side refusals (`extension.answer-too-large`, `extension.invoke-failed`) are faults with their reason.

## Cases

4 MiB − 1, 4 MiB + 1, 8 MiB, 8 MiB + 1 (refused by the cap with `extension.answer-too-large`), each as one long text and as one long number list; browser and native or MCP host.

## What the patch does

- Decoded maximum 4 × the answer cap; the wire cap stays 8 MiB. A backing or release no turn of the host was ever issued (`original_turn_ceiling`) is refused with its reason instead of waiting.
- `settle_extension_answer` returns the answer bytes unchanged on MCP and wgpu hosts, as the browser does: every extension answers Pack, so no host reads an answer as text. The MCP router hands the extension the request text itself instead of a Pack of it.
- A law decodes a 5 MiB byte-value reply (from 404a).

## Still open

- No law decodes 4 MiB − 1, 4 MiB + 1 and 8 MiB answers as long text or long number list, and none drives the refusal of a backing above the turn ceiling: the fixture caller's ceiling (256 MiB) is above anything an 8 MiB answer needs.
- Whether a browser turn's ceiling covers the largest backing of an 8 MiB number list (about 32 MiB) depends on the kernel-issued stock, which was not traced.
- Owners: receiving and kernel routing (framework), MCP router (mcp), wgpu ProgramBridge (renderer).
