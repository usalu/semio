ready to land: /Users/ueli/semio-wave-sp/1203/WS4/stage

# WS4 Does live already meet WS2's goal? Yes. Fleet-marker groups retire (12/04)
Deutsch: Ja, die Live-Fassung beendet Graph-Lesen auf dem gehaltenen Schnitt, ohne Neustart; fehlend war nur, dass Flottenmarker im Plan-Typ stehen, damit Gruppen mit Marker freigegeben werden koennen.

## Answer: live meets WS2's goal (evidence, read from live)
- Graph read is bound to the held cut: `📸️snapshot/🟦️.ts` line 23 says the digest-mode read is bound to the cut folder "so edits of the live tree never restart it" (`📌️read`).
- Live publication has no manifest gate: `⚡️caching/🕸️graph/📤️publication/🟦️.ts` gates only on lease and `generationHolds` (scheduler generation), never on tree movement. `manifestGateV1` / `retainManifestGateV1` have no production caller (only tests); `freshGraphRestartEnvironmentV1` does not exist. The live test "a live tree that moved after the snapshot never refuses or withholds graph publication" (`publication/🧪️tests/🟦️.ts`) moves 100% of the manifest files and publishes each time. Restarts from the cut gate therefore are 0 by construction (WS2 replay: 19.8 -> 0 is the same end state).
- The queued next generation is served by live's graph server refresh loop (`🙋️wanted/🛠️server/🟦️.ts` ~line 303: refresh when quiet or aged, headroom normal, no held requests). WS2's closure gate, OLD label and `next-generation.json` have no consumer on live and are not restaged; WS3's queued library has no producer on live (WS2's marker write), so it is not restaged (a library nothing calls).

## What WS4 restages: the g1-m13 headroom root cause (still on live)
Live `🧬️schema/🔣️.json` RetirementPlan `kind` enum lacks `fleet-marker`; `invalidateGroup` only retires groups whose members are all hashed and of a planned kind, so every `np` group holding `np/<24h>.json.fleet` stayed pinned (531 MB, 0 of 1.01 GB recovered). Live's separate fleet-marker closure role fix (`🚩️fleet-marker` test) only stops the "Unknown closure reference" refusal. WS4 adds `fleet-marker` to the enum (schema-first; `invalidateGroup` reads the enum, so no code change; custody stays fail-closed: unhashed or unknown kinds still pin).
- Files: schema (base baa0893d..., equals live now) and `🧪️tests/🚩️fleet-marker-groups/{🟦️.ts,🐍️.py,🔣️.json}` (new).
- Test: hand-derived 7 groups (before/now) = independent Python classifier by its own patterns; asserts enum contains `fleet-marker` and `invalidateGroup` filters by the enum. Overlay (live + stage, nice 10): 7/7 pass with the existing `🚩️fleet-marker` 4 tests and `♻️groups/busy-candidates` (which broke on my first helper-extraction variant, so the ts change was dropped).

## Queue
- `WS4 ... FR1,U3f` queued; WS3 line removed (superseded); PB1 after-column rewritten `IM1,WS3` -> `IM1,WS4`.
- PB1 caveat: its publication file is a one-line edit of WS3's staged file; with WS3 gone PB1 must restage that file on live (the identical live-based form was the one PB1 proved).
- Not run: typecheck beyond bun load; no replay re-run (gate has no consumer, nothing to replay). Overlay `~/.l/3f08/boot-WS4` deleted, nothing running.
