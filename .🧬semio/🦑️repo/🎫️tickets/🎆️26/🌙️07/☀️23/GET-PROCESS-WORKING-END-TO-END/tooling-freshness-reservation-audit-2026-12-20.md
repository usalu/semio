# Tooling freshness reservation

At the read-only capacity snapshot, PID 32632 held grant `RVZrAMj3BLCWM7qS89hLKw` labeled `tooling freshness check`, with 2048 MB reserved, 409 MB observed, `wantedMegabytes:2048`, and `upgradedAtMs:1797802302789`. Four other requests were waiting; this was a point-in-time accounting snapshot.

The label originates in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts:68–123`. Phased promotion starts a quiet check and upgrades the same reservation through `due()` when publication is due. Its label does not change on upgrade, so the label by itself does not imply the reservation must still equal the small check allocation. A `finally` releases the reservation after the work. The group caller runs capture and promotion under that scope and clears its read generation; its worker uses a cancellation timer from `promotion.group.maximumMilliseconds`, currently 1,800,000 ms (`🏗️build/🏛️sealed/🚦️trampoline/🧲️group/🟦️.ts`, `🏛️sealed/🔣️.json:68`).

The observed upgrade and low point-in-time RSS do not prove an overlong reservation bug or establish a second remote waiter. Exact current internal progress is not exposed by this snapshot; no safe repair or intervention was verified. No process, policy, service, or build was changed.

## Second grant observed

The coordinator observed the same PID release its original grant and later acquire `5uAO7Yz2ZLy3eUvFtMlsBg`, admitted at 22:01:08.574 and upgraded at 22:01:24.871; an older Cargo request was admitted at 22:01:25.101. This was a distinct reservation, not the original grant persisting beyond the deadline.

`refreshSealedGroupV1` in `🏛️sealed/🚦️trampoline/🧲️group/🟦️.ts:42–68` can legitimately take a fresh capacity reservation on each of up to three rounds. Once a round returns it releases capacity, checks coherence and, if the captures do not form a usable group, waits for the configured settle interval before the next round. Each call goes through normal admission. The worker deadline applies to the whole group run, not separately to each round. The reported sequence is consistent with another round, but without the worker internal status it does not prove that was the branch taken or that queue fairness was violated; the older Cargo admission shows progress.
