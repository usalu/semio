# 📋 Open Fleet Blockers Backlog

Sources read: the last 250 lines of `☀️08/CLEAR-WORKFLEET-BLOCKERS/coordination.md` (read in full, latest entries 19:35 on 16 Dec), `triage-feedback-1530.md` and `triage-feedback-1214.md`, the newest `result-*.md` files (`result-fwc.md`, `result-fwc-3.md`, `result-mem-memory-1216.md`, `result-ssh.md`, `result-rcu-2.md`, `result-wrv.md`, `result-mem.md`, `result-cln-served-stall.md`, `result-fly83.md`, `result-fly-flight90-plan.md`, `result-crt-test-rust.md`, `result-crt-typecheck-analysis.md`) and the blocker hits in `☀️16` (optimize ticket summary, retirement, promotion, mesh, disk and registry notes) and `☀️17` (this design). Older result files were sampled by grep, not read in full.

Cut-off criteria: an item is kept only when the latest source still states it as open, partial, drafted-but-not-landed, or unexplained. Items that a later entry reports as fixed and landed were dropped (for example the cargo deadlock that ended with flight 89 landing at 19:07, the served-stall watchdog, the uploader orphans, the upload spool pin, the retirement lift rules, and the Cargo.lock churn). Duplicates were merged. Ordering is by fleet impact, most impactful first. The count is 25, the maximum.

```json
[
  {
    "severity": "blocking",
    "category": "build",
    "summary": "repo CLI does not compile: cargo command calls session::with_compiler_custody/CompilerCustody that session never defines",
    "area": "📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session",
    "suggestion": "Land caller and callee of the compiler-custody feature in one atomic change; gate landings on a whole-workspace cargo check of the repo-cli crate",
    "suggestion_kind": "process",
    "scope": "fleet",
    "origins": [
      "g1-server"
    ],
    "evidence": "⌨️command/🦀️cargo/🦀️.rs:56 with_compiler_custody; native-binary-rollout.md line 39"
  },
  {
    "severity": "blocking",
    "category": "tooling",
    "summary": "repo self-reinstall fails: case-sensitive host filesystem required for a directory partition (21d6df69)",
    "area": "⚡️caching/💾️storage/🔒️enforcement/🏗️compiler",
    "suggestion": "Provision the funded case-sensitive APFSX compiler volume lifecycle so reinstall works on fold-safe hosts",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-server"
    ],
    "evidence": "~/.local/share/semio/repo/reinstall.log; darwin-rust-provisioning-20261217.md"
  },
  {
    "severity": "blocking",
    "category": "replica",
    "summary": "No worker reaches ready: each landing forces a full rebuild, 0 of 19 workers ready after flight 89",
    "area": "remote-execution green generation (fwc)",
    "suggestion": "Lander publishes a signed green generation and workers adopt it instead of rebuilding after every landing",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-m01",
      "g1-m02",
      "g1-m03",
      "g1-m04",
      "g1-m05",
      "g1-m06",
      "g1-m07",
      "g1-m08",
      "g1-m10",
      "g1-m11",
      "g1-m12",
      "g1-m13",
      "g1-m14",
      "g1-m15",
      "g1-m16",
      "g1-m17",
      "g1-m18",
      "g1-m19",
      "g1-m20"
    ],
    "evidence": "triage-feedback-1530.md 'Ready workers: 0 of 19'; coordination.md FWC 15:14 selection ends 'incompatible'"
  },
  {
    "severity": "blocking",
    "category": "replica",
    "summary": "Replica last-writer-wins loses edits: stale old bytes are reasserted with base equal to head",
    "area": "shared-worktree replica (journal, fold, echo guard)",
    "suggestion": "Base-hash compare-and-swap admission, reassert path removed, version journal with restore (design-replica-cas.md)",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-m12",
      "g1-m14",
      "g1-m15"
    ],
    "evidence": "coordination.md WRV 17:41 'reasserts by g1-m12/m14/m15 of the OLD bytes'; triage-feedback-1530.md row 5"
  },
  {
    "severity": "blocking",
    "category": "build",
    "summary": "Peers' half-written edits in the live tree break flight compiles and promotion (E0308, E0599, exit 75)",
    "area": "sealed promotion and flight capture (repo-cli)",
    "suggestion": "Each lane compiles its own sealed snapshot; Rust enters the live tree only with a passing cargo check in the same turn",
    "suggestion_kind": "process",
    "scope": "fleet",
    "origins": [],
    "evidence": "coordination.md FLY 16:51 'COMPILE ERROR 2 ... go.rs:141'; FLY 17:12 'E0599 ... awaits_handback'"
  },
  {
    "severity": "blocking",
    "category": "performance",
    "summary": "Build class lowers adopted build children to Background QoS, so they starve under load and stall the flight",
    "area": "framework process/priority (lowerBuildChildV1, adoptOwnedChildV1)",
    "suggestion": "Apply background priority to compile children only; never to the build child, the door or the stage-run process; report starved children in wait-state",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [
      "g1-server"
    ],
    "evidence": "coordination.md CLN 18:5x 'taskpolicy -b -p <pid> ... on every ADOPTED build child'"
  },
  {
    "severity": "blocking",
    "category": "permission",
    "summary": "After reboot cache images stay detached; launchd sh is denied hdiutil attach, so offload is 0 and graph service will not start",
    "area": "shared-worktree replica entry boot.sh (attach_images) and launcher",
    "suggestion": "Launcher falls back to the cached runtime and attaches images through the consented bun child; test with a reboot simulation",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [
      "g1-server"
    ],
    "evidence": "result-rcu-2.md 'Round 2b' and 'Proposals'; coordination.md RCU 15:25 and FLY 19:34 'repo service host start refuses'"
  },
  {
    "severity": "blocking",
    "category": "capacity",
    "summary": "CAS reserve of 61.4 GiB exceeds free space (about 44-53 GiB), so every cache put is refused as full",
    "area": "build/cas reserve policy and disk-watermark bands",
    "suggestion": "One disk arbiter planner ranking by rebuild cost per byte, with one derived reserve source",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-server"
    ],
    "evidence": "triage-feedback-1530.md 'Free space is 44 GiB, against a 61.4 GiB reserve'; coordination.md RCU 16:44 reserve traced"
  },
  {
    "severity": "blocking",
    "category": "replica",
    "summary": "Old native daemons on six boots apply nothing, and their compacted segments cannot be restored",
    "area": "replica compaction retention and supervisor adopt-store",
    "suggestion": "Adopt-store restart mode for boots 41 and later, retention floor at the lowest attested cursor, journal-gap-jump capability",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-m02",
      "g1-m07",
      "g1-m10",
      "g1-m11",
      "g1-m16",
      "g1-m18"
    ],
    "evidence": "coordination.md WRV 11:40 'OLD NATIVE DAEMON (code 5b809c52)'; WRV 12:00 'restart.json is TS-only'"
  },
  {
    "severity": "blocking",
    "category": "tooling",
    "summary": "Automatic reinstall runs orphaned (ppid 1), ignores SIGTERM and has no owner or deadline; it held the flight lock",
    "area": "repo-cli reinstall (heal, Detached::start)",
    "suggestion": "Install door honours SIGTERM as cancel, records caller pid and command, has a maximum run time, and no new start while a record is younger than that maximum",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [
      "g1-server"
    ],
    "evidence": "coordination.md COORD 15:16 'door 74330 ignored TERM 25 s'; FLY83 15:18 'FLIGHT 89 BUG FOUND'"
  },
  {
    "severity": "degrading",
    "category": "tooling",
    "summary": "Long-lived MCP fronts keep answering 'backend could not be started' after a landing and never re-resolve",
    "area": "repo mcp front (current.json resolution)",
    "suggestion": "Front re-resolves current.json on each backend call, or the client reconnects automatically after install",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [],
    "evidence": "coordination.md FLY 19:34 'they keep retrying and do not re-resolve current.json'"
  },
  {
    "severity": "degrading",
    "category": "capacity",
    "summary": "Idle grants hold waiters for hours with no holder named; gate and warden disagree on memory",
    "area": "host-capacity decision and queue (fw decision, warden)",
    "suggestion": "Lease and preemption for idle grants, the holder named in every wait, one memory model",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-m10",
      "g1-m12",
      "g1-m17"
    ],
    "evidence": "triage-feedback-1530.md row 6; result-mem-memory-1216.md 'memory level danger on g1-m10, g1-m12, g1-m17'"
  },
  {
    "severity": "degrading",
    "category": "capacity",
    "summary": "Store gc waits in maintenance admission with no progress or reason line, looks stalled for 30 minutes",
    "area": "repo cache gc area path (cache-gc, maintenance admission)",
    "suggestion": "Print the admission wait reason and holder, and give the area collector a priority class below the reserve",
    "suggestion_kind": "feature",
    "scope": "local",
    "origins": [
      "g1-server"
    ],
    "evidence": "coordination.md RCU 15:36 'area gc, 0% CPU 30 min'; gc-idle2 refused for free memory"
  },
  {
    "severity": "degrading",
    "category": "network",
    "summary": "Mesh SSH needs a manual enrolment per old-boot machine; g1-server sshd overloads past the 6 s connect timeout",
    "area": "shared-worktree sidecars/mesh (reach, enrol)",
    "suggestion": "Enrolment at every boot (self-enrol from the boot program), reach module with address union, longer escalating connect timeout",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-m01",
      "g1-m02",
      "g1-m04",
      "g1-m05",
      "g1-m07",
      "g1-m10",
      "g1-m11",
      "g1-m16",
      "g1-m18",
      "g1-m19"
    ],
    "evidence": "coordination.md SSH 11:50 'Minimum: ONE command per machine, sh ssh-drafts/enrol-once.sh'; result-ssh.md table"
  },
  {
    "severity": "degrading",
    "category": "permission",
    "summary": "Retired origin gets 401 on writes, and fleet status does not say retired versus credential",
    "area": "shared-worktree fleet-status findings (worker-cache-refused)",
    "suggestion": "Finding worker-cache-refused-retired names the cause in en and de in TS, Rust and oracle, with the lift command",
    "suggestion_kind": "fix",
    "scope": "fleet",
    "origins": [
      "g1-m08"
    ],
    "evidence": "coordination.md SSH 15:40 'm08 401 CAUSE ... retired by SW'; SSH 17:21 drafted refusal-cause"
  },
  {
    "severity": "degrading",
    "category": "tooling",
    "summary": "Three machines share host name uelis-mac-mini-5, so a roster keyed by host name misroutes calls",
    "area": "fleet mesh roster",
    "suggestion": "Key roster entries by origin id and pinned key, never by host name",
    "suggestion_kind": "fix",
    "scope": "fleet",
    "origins": [
      "g1-m01",
      "g1-m19",
      "g1-m20"
    ],
    "evidence": "coordination.md SSH 11:30 'Hostname collision: m01 m19 m20 share the host name'"
  },
  {
    "severity": "degrading",
    "category": "build",
    "summary": "Silent workers fail stages: workspace vitest path, missing launcher shim, unowned Cargo flag, repo-cli compile error",
    "area": "replica stage readiness (workspace, native, repo-mcp)",
    "suggestion": "Per-stage fault record that names the fix path, with a test per stage fault class",
    "suggestion_kind": "fix",
    "scope": "fleet",
    "origins": [
      "g1-m02",
      "g1-m06",
      "g1-m07",
      "g1-m19"
    ],
    "evidence": "triage-feedback-1214.md 'Stale stage faults of silent workers' table"
  },
  {
    "severity": "degrading",
    "category": "build",
    "summary": "Live-tree capture fails with an unexplained ENOENT on a phantom disk-watermark path and 208 entry-site refusals",
    "area": "sealed promotion capture (captureNxAuthorizerSourcesV1, sites)",
    "suggestion": "Treat ENOENT on a vanished entry as a moving-file retry; keep the failing importer and lineage in the fault row (landed for lineage, cause still open)",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [
      "g1-m12"
    ],
    "evidence": "coordination.md FLY83 16:36 'CAPTURE FAULT lstat .../disk-watermark (m12 15:06)'; FLY83 17:xx 'Computed entry site not declared' 208 times"
  },
  {
    "severity": "blocking",
    "category": "tooling",
    "summary": "Type check planning counts promotion waits and reports installed-drift false alarms, so no type verdict is produced",
    "area": "typecheck local planning budget (CRT) and sealed closure loader",
    "suggestion": "Planning budget counts active CPU time only and reports waiting separately; print the resolved package path on drift",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [],
    "evidence": "coordination.md CRT 48 'Planning the type check exceeded 600 s of active work'; TXG 15:27 'SEMIO_INSTALLED_DRIFT'"
  },
  {
    "severity": "degrading",
    "category": "test",
    "summary": "repo test-rust and test-file give false passes for non-workspace crates; 1,210 test files are unregistered",
    "area": "build/test-rust, build/test-registration",
    "suggestion": "A bare crate name resolves to every test of the crate, a zero-test guard fails, and a registration law fails on new orphans",
    "suggestion_kind": "fix",
    "scope": "fleet",
    "origins": [],
    "evidence": "triage-feedback-1530.md row 10; coordination.md CRT 15:5x-16:1x; audit-test-registration-orphans.md"
  },
  {
    "severity": "degrading",
    "category": "test",
    "summary": "Five library host-capacity tests are red at HEAD too (16 GB sizing, interrupt, disk recovery)",
    "area": "library host-capacity tests (tests/🟦️.ts)",
    "suggestion": "Make the tests independent of the host size and interrupt timing, then re-baseline",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [],
    "evidence": "coordination.md MEM 12:20 '(b) RED AT HEAD too'; FLY83 12:10 five named reds"
  },
  {
    "severity": "degrading",
    "category": "flaky",
    "summary": "Tests time out or go red under host load 100 to 170; suites run 800 to 990 s with no quiet window",
    "area": "repo test-file harness and entry, host-capacity suites",
    "suggestion": "Replace wall-clock waits with causal waits or virtual clocks, split fast and full tiers, one heavy job per lane",
    "suggestion_kind": "refactor",
    "scope": "local",
    "origins": [],
    "evidence": "coordination.md COORD 17:02 'LOAD ~160, flight 88 green run starves'; FLY83 12:10 'hostcap ... 990 s'"
  },
  {
    "severity": "degrading",
    "category": "performance",
    "summary": "Graph planning costs 30 to 70 minutes per restart and 2 to 7 GB per slice",
    "area": "graph planning (GRF2)",
    "suggestion": "Persistent memo across restarts and one plan sealed per fleet",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [],
    "evidence": "triage-feedback-1214.md ranked blocker 4"
  },
  {
    "severity": "degrading",
    "category": "other",
    "summary": "Unknown target is refused only after 29 minutes; a missing text key crashed the graph service",
    "area": "graph target resolution and text catalogue (GRF2, LIV)",
    "suggestion": "Validate the target before booking capacity; schema test that every enum has en and de texts",
    "suggestion_kind": "fix",
    "scope": "fleet",
    "origins": [],
    "evidence": "triage-feedback-1530.md row 7"
  },
  {
    "severity": "degrading",
    "category": "performance",
    "summary": "fseventsd reaches 7 to 9 GB from the upload worker; other daemons have no file-event budget",
    "area": "caching unit-cache fleet uploader, sidecars",
    "suggestion": "Shared file-event budget for every daemon, plus a tree change-rate doctor rule",
    "suggestion_kind": "fix",
    "scope": "local",
    "origins": [
      "g1-m17"
    ],
    "evidence": "coordination.md CLN 16:34 'NOT DONE: budgets for the other daemons'; triage-feedback-1530.md row 9"
  },
  {
    "severity": "degrading",
    "category": "capacity",
    "summary": "Sparse lane images hold 55 to 176 GiB per worker and gc does not shrink them; m16 has 0.8 GiB free",
    "area": "cache-gc lane images (fleet-collect cache-images)",
    "suggestion": "Reclaim idle lane images by sparse compaction when free space is below the reserve",
    "suggestion_kind": "feature",
    "scope": "fleet",
    "origins": [
      "g1-m03",
      "g1-m07",
      "g1-m12",
      "g1-m14",
      "g1-m16"
    ],
    "evidence": "result-rcu-2.md 'Remaining blockers' and 'Worker gc'"
  },
  {
    "severity": "degrading",
    "category": "tooling",
    "summary": "repo doctor is degraded: an orphan relay runs 14522 s without a parent, plus 126 type errors",
    "area": "repo doctor (relay, typecheck)",
    "suggestion": "Owner decision on the orphan relay with an end policy, and a type-error gate on the doctor path",
    "suggestion_kind": "process",
    "scope": "local",
    "origins": [
      "g1-server"
    ],
    "evidence": "result-fly-flight90-plan.md 'Doctor: degraded 0 errors 17 warnings'"
  }
]
```
