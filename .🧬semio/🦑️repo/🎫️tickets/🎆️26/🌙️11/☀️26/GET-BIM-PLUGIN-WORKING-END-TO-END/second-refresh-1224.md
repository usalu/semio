# ❓️ Why the second refresh of one wall edit steps inference again (1223e, by reading; not decided)

`S` = `…/model-graph/📡️session/🦀️.rs`, `I` = `…/model-graph/🧳️instance/🦀️.rs` in `~/.l/3f08/c/ab8fd3a47a13`.

Ruled out: same session, revision and covered demand returns without `step_cold` (S:376-378, 605-606); the 256 MiB cap (delta runs carry from the engine's stored map); equal content under a new revision recomputes nothing (planning and hashing only); the end of analysis is a partial refresh (`refresh-scope:44-54`) and the second full refresh starts before `analyseModel`; no `Demand::all` on the editor path.

`step_cold` on the stack includes planning and hashing, so the profile does not prove recomputation.

Suspects: (1) one refresh on PREVIEW (snapshot not the committed `Arc`, `render-surface:154`, I:118/141); (2) DOCUMENT reset or a throwaway session (S:438-442, 583-592; I:34-39); (3) snapshot or revision differs, or an old snapshot read after `record` (S:423, 463-490); (4) the second refresh asks for other nodes, which is legitimate.

One counter settles all four: per `finish_cold` log session name, stamp prefix, demand, fuel, `gated`, `compared`, `computed_by_kind`, `carried`, `confirmed`, `stale`.

Law: a second refresh of an unchanged revision computes no node and never calls `step_cold`; one wall edit computes each node at most once over all sessions.
