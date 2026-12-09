# Partition pin gone in every `repo cargo` run

Root cause: a source-snapshot run starts a second trampoline inside the snapshot checkout (`.l/.../repo-4`). It does not find the inherited pin in its own store, so it pins in the snapshot store and hands that token to its sealed door. The kernel then resolved the pin with `executeImplementationV1(sealedRoot)`, where `sealedRoot` is the original (live) checkout (uncommitted change in `invocation/🟦️.ts` and `📜️script.ts`). The token is not in the live store, the digest is not there either, so the lookup ended in `pinLost` after the ~60 s capture and capacity waits. Not a retention or adopt-ordering problem: the pin rows were present and owned by live pids, in the other store.

Fix: a pin and its store are one fact. New `SEMIO_SEALED_PARTITION_ROOT` (`partitionRootVariableV1`, `partitionRootOfV1`) in `🔀️partition/📌️retention/🟦️.ts`; set by the trampoline with the pin, by the entry after adopting, and by `pinnedCommandEnvironmentV1(…, root)`; stripped from promotion children; `executeImplementationV1` resolves, holds, releases and runs from that store.

Law: `📍️establish/🧪️tests/🫴️lifetime.ts` (cross-store pin, sender released before late adopt, retention keeps the group) with fixture `🗺️pin-store.json` and oracle `🗺️pin-store.py`.

Open: `🧪️tests/🔀️partition/📌️promotion.ts` expects two `this.originalRoot);` in `📜️script.ts`; a peer's edit left one.

Verification: after promoting the live store and the lane store (the source-snapshot lane keeps its own sealed store under explicit promotion: run the lane's `🚪️door/📜️script.ts` with `SEMIO_REPO_SEAL=promote`), `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-framework-pack-json` exited 0 twice in a row. Other hosts need that one lane promotion too (landing normally does it).
