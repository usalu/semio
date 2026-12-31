# Hand-over: one vanished owner settles every vanished owner

Stage `vanished-owners-go-in-one-step-stage`, `stage-sum.py` 2a2e465424f60ca3ca547798f42afa97d044de94756fcbd5813870f83b2b2eea, 4 files.

- **Why:** on 31 December the graph service dropped one removed folder per pass of 17 to 35 minutes; a command waited more than 100 minutes. See the report, section 18.
- **What:** the first vanished folder settles all vanished rows in one step. A crate or project that moved keeps its row at the new place; a manifest Git still tracks keeps its row.
- **Graph stamp:** none needed. The stage changes a file of `graph-assembly`, but only how the owner list is repaired after a vanished folder; what the graph says about the same inputs stays the same. (Accepted by the coordinating session, 31 December, 14:15.)
- **Landing:** one step, directly behind step 2 of the graph switch. Way back: `base/` of the stage.

| Paper | State |
|---|---|
| Reach | clean |
| Red on live's text | exactly the 4 new cases, 3 to 5 rounds instead of 2 |
| Tests on the stage | queued, not run |
| Types | fast-landings, joint check |
| Would-promote | not run |
