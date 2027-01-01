# semio-plugin on live: for a decision at 07:00

*State of 1 January, 02:25. The compiles are entered; their results are added below.*

## In short

Of the three breaks known in the evening **two are closed on live**, both by g1-m10:
- the missing name `OriginalMediaWirePreview` in the framework's root list: 31 December, 23:27:56 (c1a6a1e5), the same text, byte for byte, as the trial of this session
- semio-plugin-decl-app, line 170: 23:38:49 (c7d533e4), `Ok(….record(grant, cx)?)`

**One is left: the backbone.** The reactor calls `queues_empty` at two places (📄️document/🦀️.rs 369 and 435); the function left live at 21:58:41, when g1-m18's text replaced g1-m16's.

## The choice

| | A: g1-m16's text back | B: live plus the one function (proposed) |
|---|---|---|
| Files | 2 (5ee3b177, e9645fe3), `backbone-of-m16-again-stage` | 1 (d963a97c), six lines added, `backbone-gets-queues-empty-back-CHECK-ONLY-stage` |
| Whose | g1-m16, as on live until 21:58:40 | live's text of g1-m18 (4b14a995); the function is g1-m16's, word for word |
| What others lose | g1-m18's check of the document's binding before a message is sent; its strict answer (an error, not "nothing") for a channel that is closed or has another address; the type name ActorBackboneWire | nothing |
| What stays open | the same check, if it is wanted, must come back | g1-m16's refusal to close a bound channel while messages are still queued is not in live's text; both callers in the reactor ask `queues_empty` themselves first |
| Compile over live | whole-42-plugin-m16 | whole-43-plugin-joined |

Live as it is, for comparison: whole-42-plugin-m18, expected red at the two calls.

**To be asked of the authors, whatever is chosen:** did g1-m18 mean to drop `queues_empty` and the refusal, or did its text start from an older state? By the journals g1-m16 wrote 22 files of this folder on 31 December, g1-m18 only these two (and a data file, replay-frame.json, on 30 December).

**Own texts now** (02:20): g1-m16 and g1-m18 both equal live in all three files, so nobody holds unsent work here; both versions are in the hub's store and in the stage.

## Decided by the coordinating session, 02:28

B, if semio-plugin compiles over live with it, tonight between two lock groups, after: the meaning read, the backbone's own tests, base and both Macs asked again, entries for both authors before, sum and papers with fast-landings. A is off unless B is red.

## The meaning of `queues_empty` in g1-m18's newer text (read, 02:30)

- The channel's state has two queues, `inbound` and `outbound`, in both texts. g1-m18 added none; only the type of the outbound entry has another name. `begin_retire` empties the same two, and `terminal_is_empty` asks the same two.
- The marker "drained" is an entry of `outbound` without bytes (📤️atomic-actor-send.rs:131), so the function counts it: the channel is not "empty" before the marker has been taken.
- The atomic transport has queues of its own (`binding.atomic`, `original_atomic_outbound_pending`). Both callers ask for those separately, before `queues_empty`. So it was in g1-m16's text too.
- Caller 1 (line 369): not empty means "later"; empty leads to the closing of the atomic part. Caller 2 (line 435): not empty is answered with "retirement-pending"; empty is followed by `begin_retire` in the next statement, with nothing awaited between. By reading nothing can come in between there.
- NOT CHANGED by the six lines, and worth a question to the authors: g1-m16's `begin_retire` refused a bound channel that still had messages; live's empties it. Three other places call `begin_retire` without asking (document 395 and 418, the cleanup pump 658). That is so on live since 21:58:41.

## The same function on g1-m03 (found 02:27)

An author on g1-m03 wrote the same function on 31 December, 23:42:46, unsent: live's text plus the same code word for word, with another comment ("Whether both message queues are drained, so retiring the channel drops nothing."). Proposed: land that text (74d4c5db, `backbone-of-m03-stage`, c395a6a3753d679e…) instead of this session's. Compile: whole-46-plugin-m03.

Own texts of the file elsewhere (secured in own-texts-secured/backbone-2027-01-01): g1-m02 7b3e8ff7 (31 December, 21:59:49, three more modules, no `queues_empty`), g1-m12 8dc81811 (25 December). g1-m05 has an older state of live. All others that answered equal live.

## Results

- whole-41-xlsx, live of 02:14 (02:19 to 02:25, g1-m10): red at semio-plugin-runtime-ops-document only, the two calls of `queues_empty`; 422 units compiled. This is the "before".

(follow)
- whole-42-plugin-m18, live of 02:17 as it is (02:20 to 02:28, g1-m22, 376 s, 434 compiled, 372 from the cache): semio-os-store-backbone green; RED at semio-plugin-runtime-ops-document only, the two calls of `queues_empty`; semio-plugin not reached.
- whole-44-backbone-six and -live, the backbone's own tests: the SAME four errors with and without the function, all in live's replay-ordinary-test.rs (lines 10, 21, 49, 50: no field `result` on RetainedWorkPoll). So the tests cannot run on live at present, and the function changes nothing for them.
- Joining on g1-m02, with the sync's own code (mergeTextV1): clean; its three module lines and `queues_empty` are all in the result. The same for g1-m12.
- Word of the coordinating session, 02:32: g1-m03's text, 74d4c5db, lands if whole-46-plugin-m03 is green.
- **whole-43-plugin-joined** (this session's six lines, g1-m22, 02:40): GREEN, 0 errors.
- **whole-46-plugin-m03** (g1-m03's text, the one that lands, g1-m22, 02:43:57, 140 s): **GREEN, 0 errors**; semio-os-store-backbone, semio-plugin-runtime-ops-document and semio-plugin really compiled.
- Last look 02:44:21: unchanged. Entries g1-server-4192 to 4195. Everything with fast-landings for the GO at 02:45.
