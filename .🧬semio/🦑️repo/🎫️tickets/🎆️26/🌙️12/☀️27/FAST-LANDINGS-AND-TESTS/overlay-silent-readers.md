# 🙈️ Readers that join `.cache/f` themselves

A miss here is silent: the overlay leaves the place out and nothing reports the ask (`machinePathV1` in
TypeScript is the only reporting path). Only places that are left out are listed; shared and cloned ones are
there, and an overlay's own records are rightly empty. `R/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/`,
`P/` = `🧰️framework/🔨️modules/🏃️process/`. Taken from the reference capture of 13:00; line numbers are the live tree's then.

## A: a safety or authority decision is taken as if nothing were there

### TypeScript (20)

- `conflicts` — `R/🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🟦️.ts`:13,14,120
- `daemon.lock` — `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:1088
- `held-puts.json` — `R/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧱️held-puts/🟦️.ts`:65
- `held-puts.json` — `R/🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts`:45
- `identity` — `R/📚️library/🏗️build/🌐️remote-execution/🛰️agent/🩺️readiness/🟦️.ts`:10
- `index` — `R/🤝️shared-worktree/🌿️git/🟦️.ts`:60
- `index` — `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:1881
- `index` — `R/🤝️shared-worktree/🩺️attest/🟦️.ts`:110
- `index-base` — `R/🤝️shared-worktree/🌿️git/🟦️.ts`:57
- `index-base` — `R/🤝️shared-worktree/🩺️attest/🟦️.ts`:110
- `index-rebase` — `R/🤝️shared-worktree/🌿️git/🟦️.ts`:763
- `last-good.json` — `R/🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts`:323
- `newer-code-escalated.json` — `R/🤝️shared-worktree/🔁️replica/🆕️newer-code/🟦️.ts`:67
- `pending-restores.json` — `R/🤝️shared-worktree/🔁️replica/🩹️pending-restores/🟦️.ts`:5
- `refused-paths.json` — `R/🤝️shared-worktree/🛡️resilience/🟦️.ts`:695
- `release-queue.jsonl` — `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:3798
- `repair` — `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:1049
- `replica-status.json` — `R/🤝️shared-worktree/🔁️replica/🏮️status/🟦️.ts`:37

### .mjs (3)

- `daemon.lock` — `R/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs`:727
- `daemon.lock` — `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`:671
- `identity` — `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`:369

### Rust (13)

- `identity` — `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet/✍️fetch/🦀️.rs`:52
- `identity` — `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🦀️.rs`:88
- `index` — `R/⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/📋️status/📊️facts/🦀️.rs`:126
- `index` — `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🩺️workers/🌳️trees/⚖️judge/🦀️.rs`:93
- `index` — `R/🤝️shared-worktree/🌿️git/🦀️.rs`:47
- `index` — `R/🤝️shared-worktree/🔁️replica/📇️book/📖️path/🦀️.rs`:21
- `index` — `R/🤝️shared-worktree/🩺️attest/🕳️gap/🦀️.rs`:64
- `index-base` — `R/⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/📋️status/📊️facts/🦀️.rs`:67
- `index-base` — `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🩺️workers/🌳️trees/⚖️judge/🦀️.rs`:93
- `index-base` — `R/🤝️shared-worktree/🌿️git/🦀️.rs`:44
- `index-base` — `R/🤝️shared-worktree/🔁️replica/📇️book/📖️path/🦀️.rs`:20
- `index-base` — `R/🤝️shared-worktree/🩺️attest/🕳️gap/🦀️.rs`:64
- `replica-status.json` — `R/📚️library/🏗️build/🩺️doctor/🔎️probes/🌊️replica/🦀️.rs`:41

## B: a gate, a test or a choice of route could come out differently without saying why

### TypeScript (21)

- `gates` — `R/🤝️shared-worktree/🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts`:73
- `groups` — `R/🤝️shared-worktree/🧩️change-group/✍️change/🟦️.ts`:17,59
- `groups` — `R/🤝️shared-worktree/🧩️change-group/🟦️.ts`:35
- `health.json` — `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts`:297
- `health.json` — `R/🤝️shared-worktree/🛡️resilience/🟦️.ts`:655
- `hints` — `R/🤝️shared-worktree/🎣️tiers/🟦️.ts`:55,58,61
- `hints` — `R/🤝️shared-worktree/🧩️change-group/🟦️.ts`:130
- `inputs` — `P/📦️artifacts/♻️input-store/🟦️.ts`:22
- `observed` — `R/🤝️shared-worktree/🌿️git/🟦️.ts`:215
- `ready` — `R/🔋️power/🎟️jobs/🟦️.ts`:13
- `ready-census.json` — `R/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts`:124
- `sets` — `R/🤝️shared-worktree/🔁️replica/🧳️change-sets/🟦️.ts`:50,51,89,93
- `sidecars` — `R/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🟦️.ts`:51
- `sidecars` — `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts`:63,242

### .mjs (2)

- `closure-content` — `R/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs`:920
- `owner-pool-waves` — `R/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs`:40

### Rust (2)

- `remote-operations` — `R/📚️library/🏗️build/🚢️fleet-status/⌨️command/📊️status/🏃️running/🦀️.rs`:9
- `sidecars` — `R/📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs`:560

## C: only speed, reporting or diagnosis suffer

### TypeScript (20)

- `addresses` — `R/🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts`:343
- `agents` — `R/📮️agent-mesh/📬️mailbox/🟦️.ts`:6
- `boot` — `R/🤝️shared-worktree/🔁️replica/🆕️newer-code/🟦️.ts`:68,160
- `boot` — `R/🤝️shared-worktree/🔁️replica/📜️script.ts`:26
- `boot` — `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🐕️activity-watchdog/🟦️.ts`:58
- `boot` — `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts`:35,725
- `boot` — `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🩺️ready-watchdog/🟦️.ts`:41
- `boot` — `R/🤝️shared-worktree/🛡️resilience/🟦️.ts`:794,847,997
- `diagnostics` — `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts`:461,471,553
- `git-index.json` — `R/🤝️shared-worktree/🌿️git/🟦️.ts`:650
- `restart-handled.json` — `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:1059,1065
- `verify-report.json` — `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:1068
- `verify-request.json` — `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:1068

### .mjs (11)

- `boot` — `R/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs`:74,75,77,80,121,310,810,839,878,1339,1621

### Rust (17)

- `backlog-observation.json` — `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🌊️backlog/🦀️.rs`:109
- `backlog-observation.json` — `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🧭️native/🦀️.rs`:62
- `boot` — `R/🤝️shared-worktree/🎣️tiers/🦀️.rs`:674,689
- `boot` — `R/🤝️shared-worktree/🔁️replica/🔄️engine-refresh/🧾️proof/🦀️.rs`:105
- `boot` — `R/🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs`:211
- `boot` — `R/🤝️shared-worktree/🔁️replica/🔬️engine-compare/🦀️.rs`:17
- `boot` — `R/🤝️shared-worktree/🔁️replica/🔭️engine-drift/🦀️.rs`:9,12
- `boot` — `R/🤝️shared-worktree/🔁️replica/🧾️manifest-proof/🧮️digest/🦀️.rs`:9,12,15
- `dashboard-observations` — `R/🎛️dashboard/🤖️journey-driver/🏋️load/🦀️.rs`:95
- `dashboard-observations` — `R/🎛️dashboard/🤖️journey-driver/🧭️journeys/🦀️.rs`:529,1369
- `fleet-sidecar-closure.json` — `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet/🦀️.rs`:107
- `fleet-status-generation.json` — `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🕰️generation/🦀️.rs`:88

## Unranked: the folder `.cache/f` itself is joined and names are added later

205 lines; which places they read cannot be told from the line.

- `R/📚️library/🏗️build/🏡️resident/🔐️consent/🔎️probe/🟨️.mjs`:8
- `R/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs`:20,39,40,74,81
- `R/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🔬️inference/🟨️.mjs`:24,39,41
- `R/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🔱️warm/🟨️.mjs`:18
- `R/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs`:821,831,917
- `R/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs`:814,920
- `R/🤝️shared-worktree/👷️worker-status/🟨️accounts.mjs`:271
- `R/🤝️shared-worktree/👷️worker-status/🟨️identity.mjs`:111
- `R/🤝️shared-worktree/👷️worker-status/🟨️status.mjs`:143,320,383
- `R/🤝️shared-worktree/👷️worker-status/🟨️topology.mjs`:52
- `R/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs`:74,75,77,80,103,121,310,620,674,727,743,810,839,878,1302,1339,1459,1494,1514,1621,1678,1725,1734,1757
- `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🟨️.mjs`:41
- `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`:369,671,737,776,1209,1776
- `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/🟨️.mjs`:147
- `R/⌨️cli/🧭️repo-cli/📊️execution-status/🦀️.rs`:33,124
- `R/⌨️cli/🧭️repo-cli/🦀️.rs`:308
- `R/🎛️dashboard/🌀️daemon/📊️fleet/🦀️.rs`:504
- `R/📚️library/🏗️build/🚢️fleet-status/⌨️command/📊️status/🏃️running/🦀️.rs`:9
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🌊️backlog/🦀️.rs`:109
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet/✍️fetch/🦀️.rs`:52
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet/🦀️.rs`:107
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet/🧭️resolve/🦀️.rs`:39,59
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🔌️context/🧭️native/🦀️.rs`:60,130
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🕰️generation/🦀️.rs`:88
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🚀️offload/🦀️.rs`:120
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🧭️native/🦀️.rs`:62
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/🩺️workers/🌳️trees/🦀️.rs`:67
- `R/📚️library/🏗️build/🩺️doctor/🔎️probes/🌊️replica/🦀️.rs`:41
- `R/📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs`:138,537,560,644
- `R/🚧️blockers/🏷️origin/🦀️.rs`:40
- `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🦀️.rs`:88
- `🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs`:165
- `P/📦️artifacts/♻️input-store/🟦️.ts`:22
- `R/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🌐️environment/🟦️.ts`:23
- `R/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts`:124
- `R/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts`:220
- `R/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🟦️.ts`:51
- `R/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🛌️catch-up/🟦️.ts`:41
- `R/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧱️held-puts/🟦️.ts`:31,65
- `R/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️crashes/🟦️.ts`:64
- `R/📚️library/🏗️build/🏛️sealed/🌱️recovery/🏃️run/🟦️.ts`:17
- `R/📚️library/🏗️build/🔬️typecheck/⌨️command/🟦️.ts`:41
- `R/📚️library/🏗️build/🕸️graph/💽️persist/📤️publish/🟦️.ts`:86
- `R/📚️library/🏗️build/🚉️land/📡️published/🟦️.ts`:33
- `R/📚️library/🏗️build/🚢️fleet-status/🖥️hosts/🛰️sidecar/🟦️.ts`:40
- `R/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🟦️.ts`:174
- `R/📚️library/🏗️build/🧭️invocation/🗓️schedule/📜️task-log/🟦️.ts`:12
- `R/📮️agent-mesh/📬️mailbox/🟦️.ts`:6
- `R/📮️agent-mesh/🔔️notice/🟦️.ts`:8
- `R/🔋️power/🎟️jobs/🟦️.ts`:13
- `R/🔋️power/📜️script.ts`:17
- `R/🤝️shared-worktree/🌿️git/🟦️.ts`:215,219,317,535,650,651,680,763,772,957,1218,1257,1263,1273,1468,1554,1576
- `R/🤝️shared-worktree/🎣️tiers/🟦️.ts`:61
- `R/🤝️shared-worktree/👷️worker-status/📜️script.ts`:93,124
- `R/🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`:161,415,504
- `R/🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts`:39
- `R/🤝️shared-worktree/🔁️replica/🆕️newer-code/🟦️.ts`:62,67,68,107,160
- `R/🤝️shared-worktree/🔁️replica/🏮️status/🟦️.ts`:37
- `R/🤝️shared-worktree/🔁️replica/🐕️apply-stall/🟦️.ts`:83
- `R/🤝️shared-worktree/🔁️replica/📇️book/🟦️.ts`:18
- `R/🤝️shared-worktree/🔁️replica/📜️script.ts`:26
- `R/🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🟦️.ts`:13,14,120
- `R/🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts`:14
- `R/🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts`:317
- `R/🤝️shared-worktree/🔁️replica/🚧️quarantine/🟦️.ts`:70,76,102,161
- `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🐕️activity-watchdog/🟦️.ts`:58
- `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts`:35,36,129,221,297,461,471,725
- `R/🤝️shared-worktree/🔁️replica/🛟️supervisor/🩺️ready-watchdog/🟦️.ts`:41
- `R/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts`:276,277
- `R/🤝️shared-worktree/🔁️replica/🟦️.ts`:241,1049,1059,1064,1065,1068,1088,1094,1113,1387,3655,3656,3696,3737,3738,3798,4145,4173,4449,4507,4706
- `R/🤝️shared-worktree/🔁️replica/🥾️bootstrap/🟦️.ts`:135,143,339,347,353,375
- `R/🤝️shared-worktree/🔁️replica/🧩️converge/🟦️.ts`:126
- `R/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts`:496
- `R/🤝️shared-worktree/🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts`:73
- `R/🤝️shared-worktree/🔁️replica/🧳️change-sets/🟦️.ts`:50,51,89,93,135
- `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts`:63,242
- `R/🤝️shared-worktree/🔁️replica/🩹️pending-restores/🟦️.ts`:5
- `R/🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts`:427,579,580
- `R/🤝️shared-worktree/🗺️topology/📜️script.ts`:13
- `R/🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts`:323,343,421
- `R/🤝️shared-worktree/🛡️resilience/🟦️.ts`:655,695,794,847,997
- `R/🤝️shared-worktree/🧩️change-group/✍️change/🟦️.ts`:17
- `R/🤝️shared-worktree/🧩️change-group/🟦️.ts`:35,130
- `R/🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts`:26
