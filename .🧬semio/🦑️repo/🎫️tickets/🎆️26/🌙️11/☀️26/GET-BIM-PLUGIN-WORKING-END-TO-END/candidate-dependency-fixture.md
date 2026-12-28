# Candidate dependency fixture contract

The six authored language-neutral vectors in `candidate-dependencies.cases.json` expose their verdict as `expected`, while `candidate-dependencies.test.ts` read the nonexistent `valid` field. The test now consumes the authored field; no production behavior or fixture values changed. The previously restored lockstep fixture remains in use.

All 11 focused tests passed in `20261227T044039698Z-85054-1e0l7g`, including the existing graphlib dependency projection and cycle oracle, reservation checks and lockstep cases. The earlier red run was `20261227T043952202Z-82898-d0dxav`.
