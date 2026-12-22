# OS MCP compiler retry and capacity

The managed Cargo artifact producer has two distinct retry policies. A typed compiler disk-full failure permits one rerun after bounded collection; arbitrary Cargo exit 101 does not. A classified admission or memory-only temporary refusal permits repeated attempts with exponential backoff and released per-attempt custody until success, a terminal diagnostic or original-owner cancellation. The MCP snapshot staging layer separately retries classified concurrent edits. The reported scheduler line is consistent with the admission temporary-failure route, but the prior q log was already collected before this audit, so the exact typed caught error was not independently recovered.

The OS MCP stdio gateway owns an AbortController for staging and aborts it on shutdown. The Repo scheduler has a supported prioritize command for an identified waiting capacity request, and scheduler cancel applies only to a scheduler ticket. At observation, scheduler status was idle; capacity status no longer listed the prior MCP PID 45951, while the Layout PID 61133 held its 4096 MB grant. No owned scheduler ticket or safe pause for the separate MCP wrapper was established. No process was signalled and no policy was changed. A fairness change would require scheduler-level evidence of competing requests and must preserve the admitted owners, rather than disabling a valid tempfail retry.

The later observed beyond-host countdown comes from awaitBeyondHostV1. The unclaimed offer starts with a 20-second window, extends to the estimated local wait up to 30 minutes once a worker is known busy, and returns a local fallback after the remaining window expires. Local execution is still gated by memory admission. If a worker reaches EXECUTING, the unclaimed timer is cleared and the actual remote operation is awaited under its separate execution deadline. The progress line lists scheduler queue holders generally, not proof this unit is executing on them.

The offer timer aborts its client stream; scheduler detach delays cancellation by the configured linger interval and, if already executing then, sends a worker cancellation request. The client does not synchronously prove the remote side has stopped before returning a fallback. No policy or live process was changed in this read-only audit.

## Scoped Local Startup Cancellation

At 21:12 UTC the fresh Layout Cargo attempt was running on the same backing, with 2,411 MiB free against its 2,048 MiB reserve. I cancelled the auxiliary local OS MCP startup through its owning group after verifying the exact workspace and process ancestry, the native Cargo target, and the absence of a serving process, publication reader or TCP connection on that startup. The independent Layout root and component stage stayed running. The repeatedly restarted auxiliary service had not published an MCP process.

The cancelled Cargo writer did not write its normal terminal record. The collector therefore used a separate exact cancellation proof. It checked the observed departure of the wrapper, child and Cargo process, the lane creation time and inode, the singleton compiler log's full SHA-256, the original product identity and live/restart/build holds, then used managed removal with receipt retention. The dry run checked those facts first. Collection `20261220T211331758Z-75958-tmlplc` reclaimed 3,571,658,752 bytes and left 5,736 MiB free. No Cargo success or compiler failure is inferred from this interrupted attempt.

## Second local contention during the codec check

At 22:32 UTC the live browser compiler held its validated 227f88f cut and the focused codec check waited for 1528 MB. The local Codex-started OS MCP setup held 2048 MB and its compiler scratch occupied about 1.8 GiB. Process lineage proved that the exact group 52049 contained the local stdio startup and Cargo compilation, with no serving executable in that startup. Run `20261220T223259618Z-78838-c684au` sent graceful termination to that group. The browser compiler and queued codec check stayed active. The focused check then received its 1528 MB admission at 22:33 UTC and encountered a stale framework lock. The scoped lock command repaired the manifest changes, and the next locked check began Cargo work. No manual deletion was applied to the live MCP lane.

## Codec retry admission

At 22:57 UTC, a second pair of local Codex OS MCP preparations competed with the warm codec check. I verified the group ancestry and observed the catalog-only stage in group 9754 and the `semio-os-mcp` Cargo child in group 8013. Neither group contained a serving MCP executable. I gracefully cancelled these two preparations under run `20261220T225802550Z-16994-lr2xgq` and run `20261220T225819131Z-17427-yqklup`. The warm codec check obtained its 1,136 MB reservation and started the actual raster crate. The retained prototype build remained active.


## December 21 catalog-only MCP preparation

The local Codex OS MCP preparation held both a 1,698 MB command reservation and a 1,024 MB interaction reservation after about 20 minutes. Its exact group consisted of the Repo wrapper and script, with a separate owned reaper. I verified the Codex app-server ancestry, exact workspace, absence of any serving child and absence of network sockets. Run `20261221T003203280Z-19631-irxkhu` issued graceful termination only to that group. The Hub native check, the replacement Layout capture and the independent fleet worker were outside that process group.


## December 21 concurrent MCP restarts during retained Cargo

At 00:59 UTC two automatic Codex OS MCP preparations were again present. One had a native compiler writer in the same backing, with growth requests queued. Its exact cargo child built only `semio-os-mcp` in the auxiliary lane. The other moved from catalog preparation to synchronization. After checking both app-server lineages, group membership and absence of serving listeners, I gracefully cancelled the two preparation wrappers. The first cancellation completed in `20261221T005929753Z-57641-mul5mr`; the same run correctly refused to act on the changed second process tree. I inspected the second tree again and cancelled its synchronization in `20261221T005946721Z-58259-qs9ano`. The fleet worker and Layout's retained WASI build were outside both groups.


At 01:21 UTC another pair of automatic MCP preparations had restarted. The active native child was writing to the same compiler backing while its product had no serving listener. I verified and stopped both wrappers in `20261221T012144727Z-97823-2s0tsj`. The lane's two Cargo logs then held actual terminal signal records, and there was no live, build, or restart hold. The established collector's dry run `20261221T012153075Z-97986-3cx13j` confirmed those records. Managed collection `20261221T012201581Z-98117-2en6mp` recovered 1,321,119,744 bytes and kept the active Layout lane and fleet worker separate.


The next Layout capture initially waited for memory behind another automatic MCP preparation. In `20261221T013100929Z-13758-muvjz5`, I identified and stopped only its two local preparation groups. The managed collector verified the new lane's terminal signal and no outstanding hold, then recovered 1,606,021,120 bytes in `20261221T013117684Z-14039-ds3mur`. The current Layout capture continued separately.
