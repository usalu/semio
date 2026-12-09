# g1-framework fork B: graph, native-build storage, process invocation

Status per case. "Probe" = contract-probe.ts; "run" = `repo run @semio-tech/repo-test-domain:test-parity`. The machine was capacity-blocked for hours (memory floor, 15-20 requests ahead), so only the probe of the gate case completed; every other probe, all parity runs and the typecheck stayed queued (outputs in `🗑️generated/test-contract/g1-framework/B-*.txt`).

## 💾️storage/🧪️tests/🎟️gate
- Oracle `python-sqlite3-native-storage` (new, `💾️storage/🔮️oracles/🔣️.json`, native/hostImplementation typescript, CPython sqlite3 recursive lineage CTE; same shape as the leases entry `python-sqlite3`). Profile `ordered-json-v1`, capability `native-storage-reservation-lineage`.
- Adapter: `🟦️.ts` (subject = real `acquireNativeStorageV1`/`requireNativeStorageReservationV1` over real derived controls, Ajv-validated corpus; oracle = python sqlite3 over edge/liveness tables). Two differential scenarios (accepted rows, refused rows).
- Fixture moved to `🧪️tests/🧫️fixtures/🎟️gate/🔣️.json` (`shared://🎟️gate/🔣️.json`); stray case json deleted.
- Probe: blocking=0 (completed). Parity run: not run (capacity).

## 🏃️process/.../📥️invocation/🏃️process/🧪️tests/{🌊️drain, ⏳️renewable-cleanup-funding, 📈️progress}
- New manifest `📥️invocation/🏃️process/🔮️oracles/🔣️.json` with oracles `python-sqlite3-script-process` (drain, renewable funding; python sqlite3 rule tables) and `sqlite-script-progress` (native/typescript, SQLite via bun:sqlite; progress).
- drain: 4 differential scenarios (legacy 3 tests); subject runs real Originals/loans/cancellation, oracle restates admission rules in SQL. Weakness: oracle for the join scenarios is a rule table, not an independent execution.
- renewable-cleanup-funding: 1 scenario; subject = real funded body window and wait, oracle = SQLite arithmetic (maximum - reserve vs idle, bounds).
- progress: the 26 legacy `test()` bodies were converted mechanically into 26 scenario functions (`🟦️.ts`), one `@id` each, `🥒️.feature` generated from the titles. LIMITATION (honest): each body still self-judges against its inline bun:sqlite oracle; the subject handler runs the body and returns `{id, verdict:"agree"}`, the oracle handler returns the same verdict without executing, so parity itself is trivial; the real differential is the inline SQLite assertions. Splitting the 73 KB of dense bodies into separate oracle/subject halves is the remaining work. Fixtures moved to `🧪️tests/🧫️fixtures/<case>/🔣️.json`; legacy `test(...)` registrations deleted (files rewritten in place).
- Probe/run: queued, unverified.

## 🕸️graph/🧪️tests/🧩️native-prerequisites
- Oracle `networkx-native-prerequisites` (python networkx >=3.6.1, ancestors + topological_generations; already a `test-oracle` in the dependency baseline), manifest `🕸️graph/🔮️oracles/🔣️.json`.
- Adapters: `🟦️.ts` (subject only: `cacheInternals.withNativePreparation` of the build-graph inference over the committed owners/consumers) and `🐍️.py` (oracle only). Two scenarios from the old feature; fixture copied from the legacy test to `🧪️tests/🧫️fixtures/🧩️native-prerequisites/🔣️.json`.
- Stray `🥒️renderer-inputs.feature` deleted: its three scenarios (browser/native renderer inputs, session catalog, foreground failure) exercise the draw playground and need the app-level catalog contribution (`✏️s/🧑‍💻dev`), which the framework module must not import; the legacy bun test in `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️native-prerequisites/🟦️.ts` (outside this group) still covers them with Nx as its oracle and remains untouched. Nx itself was not registered as an oracle: the dependency baseline classifies it `repository-tooling`, not `test-oracle`.
- Probe/run: queued, unverified; the Nx scheduler half of the legacy first test is not carried (networkx replaces it).
