# 🖌️ Site version 1 in the browser: observations by the coordinator (2026-12-24, 16:09-16:16)

Page: `/private/tmp/p6/site-v1` served at 127.0.0.1:6173, desktop app browser pane (Chromium), l2 of 13:28 with worker-turn-budget, release, wasm-opt.

## Observed
1. **Demo does not open.** Slots `live=1/64`, then `live=0/64`; after about 30 s the page shows "Example Demo could not be opened: The app has not confirmed completion", console `input #2 setActiveExample refused: completion-unconfirmed`. The document stays empty, without layers.
2. **Commands commit.** Actions › Add Layer › Pixel: layer appears within 6 s, navigator updates, History shows `Create layer "Layer"`, Check In (1).
3. **Stroke 1 does not finish.** Preview stays, at the wrong place (offset, canvas corner). After 10 s no history entry, navigator empty.
4. **Stroke 2** (about 95 s later): pointerdown/up/lostpointercapture normal. At pointerup a turn with a `commandPage` (1,187 bytes, seq 76, commandCount 1) goes to the worker, then empty turns, then three `semio.typed-operation-ack.v1` messages within 200 ms. **Afterwards the navigator shows stroke 1**, at the right place. Stroke 2 is not shown, both previews stay.
5. Opening History: turns incl. `job-completed` and three more acks; no stroke in the list, Check In still (1). Several seconds later the plugin **dies**:
   `original-turn.semantic plugin.internal.prior-outcome: runtime live cleanup faulted for instance 1: a prior step outcome faulted or was cancelled [prior-outcome] (last reading: prior outcome ended: source hold retirement lost its retained reply; last progressing owner: host-crossing)`, then `actor-trapped`, `actor-instance-lost`, `a document port could not be retired: actor-poll.terminal`. Recovery card appears.

Every turn sent by the page has `budget {fuel 50000000, wallMs 100, memoryBytes 268435456, maxEffects 64, …}`.

## Inference, not proven
One cause may explain 1, 3, 4 and 5: a reply of a host crossing (retained reply) gets lost or is taken by another owner, so an operation waits until some later turn moves it on, or never ends. The command queue itself is not blocked (2). Not established: whether `worker-turn-budget` causes it (64 steps per turn could post a second crossing while the reply of the first is still retained).

## Also seen
- Empty document: no visible way to add a layer except Actions › Add Layer; status "Select a pixel layer to edit".
- One 404 while loading.
