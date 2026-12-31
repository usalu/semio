# 🧾️ Tests that fail on live as well

From the long run on the gate chain, 30 December 2026, 16:22. Each fails with the same counts without the chain, so the chain is not the cause. At most five lines a file are kept. None has an owner yet.

## 🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts
19 pass 2 fail
- error: expect(received).toBe(expected)
- build resident roots authenticate growth and release all bookings
- error: Expected and actual values must be numbers or bigints
- root owner observations use the real tree unless explicitly injected

## 🌡️host-capacity/🧪️tests/⏲️service-held/🟦️.ts
0 pass 1 fail
- the file does not load; for service-held: it asks for names that live does not have yet, they come with the waiting item d

## 🌡️host-capacity/🧪️tests/⚖️fair-admission/🟦️.ts
4 pass 1 fail
- error: after 301000 ms
- no smaller run and no growth of a running grant is admitted ahead of an aged head that the room cannot carry yet

## 🌡️host-capacity/🧪️tests/⛓️hold-and-wait/🚪️gate/🟦️.ts
2 pass 1 fail
- two running grants that both wait for the growth of their work: the youngest is preempted, finishes its body and the other grows

## 🌡️host-capacity/🧪️tests/🌊️growth-starvation/🟦️.test.ts
4 pass 2 fail
- error: a patient head reserves its memory: growth that does not fit beside it is held
- a patient head reserves its memory: growth that does not fit beside it is held
- error: growth-large
- a patient head holds back every growth that would leave less than its need, however many fresh requests follow

## 🌡️host-capacity/🧪️tests/🌤️followup.test.ts
10 pass 1 fail
- error: e2e run, envelope declared
- A declared envelope sizes an end-to-end target at what its workers hold, and the test-worker policy counts on it

## 🌡️host-capacity/🧪️tests/🎈️unadmitted-charge/🟦️.ts
1 pass 3 fail
- error: expect(received).toEqual(expected)
- the shipped policy is the policy of the language-agnostic cases
- error: expect(received).toEqual(expected)
- every case is charged as the hand-written answer and the independent Python oracle say
- error: expect(received).toBe(expected)

## 🌡️host-capacity/🧪️tests/🎟️lane-loan/🌱️growth.test.ts
0 pass 1 fail
- error: idle host: the growth of the only grant is admitted by the lane loan
- a growth of the only running grant borrows the idle lane and a second running grant keeps it waiting

## 🌡️host-capacity/🧪️tests/🎟️lane-loan/🟦️.test.ts
0 pass 1 fail
- error: expect(received).toEqual(expected)
- the borrower is traced as a lane loan and its spare is available - floor - charge with the lane given back

## Open fault of a test: `🚦️ready/🧪️tests/🗃️store-writer/🟦️.ts` turns red from load (30 December, 21:30)
- It measures real time: a write may take 60 ms, the event loop may be 100 ms late, one case ends at 120 s. A good write that is slow is given up, and the test finds no file.
- Runs today: 19:40 9 of 9 green; 20:50 two red (`taskpolicy -b`); 21:18 five red (`-c utility`, load about 70); alone at 21:08 and 21:16 9 of 9 green, on live and on the stage of `restart-keeps-its-proof` alike.
- A test must not turn red from load. Cure in work: `store-writer-test-drives-its-time-stage`, the test drives its time itself; no limit is raised.
- **Rust, tool server (31 December, 04:02):** `build_surface::build_report_schema_is_listed_and_serves_the_authored_document`, `🔌️mcp/🏗️build-surface/🦀️.rs:429`, `unwrap()` on `None`. The test asks for the resource `repo://build-report-schema`; no code on live registers it (searched: only the test and its fixture name it). Seen with `cache-disk-is-declared-stage`, which changes two JSON files and no resource; on live itself the test was not run. Either the resource was never built or it was lost: open, belongs to the tool server.
