# Repo graph failure: Closed generation fragment required: unknown edgesEnv

## Symptom
`repo run <any target>` (and the resident `ready` daemon, 7 attempts, and `repo test-file`) failed or stalled with
`The resident service met the same unexpected failure N times in a row: Original closure read child refused: Error: Closed generation fragment required: unknown edgesEnv`.
Service log: closure-read-failure on `generations/o/0001b09c...json.br`, kind `generation-fragment`, check `payload-authentication`.

## Root cause
Today at 11:05 the generation documents were reshaped (`🕸️graph/🕰️generations/📖️documents/🟨️.mjs`: `edgesEnv` removed from fragment and owner rows, `edgesReads` required). The graph store image (`.cache/b/g/m`) still held 5390 fragments from 16 Nov that carry `edgesEnv`. The storage closure scan (`⚡️caching/…/🧾️closures`, worker `👷️closure-read-worker`) authenticates every `generations/o/*` member with the current closed reader, so one old fragment refused the whole scan, deterministically, for every command. The record format marker (`graph-records-v2`) was not bumped with the incompatible record change, so the store was not recognised as a prior-format store and nothing offered the sanctioned reset.

## Fix
* Bumped the graph record format to `graph-records-v3` (`⚡️caching/…/📥️opening/🏪️store/📇️format/🧬️schema/🔣️.json`, two places) so the prior-format store is refused up front with the typed remedy `repo-cache-reset:cache-reset-graph` instead of crashing the scan.
* Test `…/📇️format/🧪️tests/🟦️.ts`: the current marker is `graph-records-v3`; the prior `graph-records-v2` marker is now one of the refused markers (outcomes read / refused / refused / refused). `repo test-file` passed 7 of 7.
* Reset the inactive graph store: `repo run repo-cache-reset:cache-reset-graph` (retired the 12 GB image, cold re-derive follows).

No other ticket was working on it (checked ☀️28 to ☀️30; the 18 Oct ticket documented an earlier, different edgesEnv cause).

## Verification
See the end of this file.
