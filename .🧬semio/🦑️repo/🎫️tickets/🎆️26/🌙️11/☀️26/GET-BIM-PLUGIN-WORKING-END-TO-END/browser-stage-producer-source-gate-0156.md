# Reviewed stage source gate before browser production

`withOwnedReviewedStageSourceV1` in the ticket binding module now acquires the first-party managed checkout hold for the real workspace, validates the selected reviewed descriptor and patch, all 27 q0 postimages and the pinned House input, and runs its callback while the hold remains active. It needs no compiler receipt, making it usable as a pre-spawn source gate. The existing post-build verifier reuses this scope and separately requires the unique BIM Wasm artifact and all 17 matching runtime compiler inputs. Unknown stage names, stale/mixed source or mismatched cut refuse before the callback.

This is a ticket-owned integration prerequisite, not a new producer entry: it is not wired into the Original-owned browser builder, does not mint a prepared component capability or capacity grant, and cannot turn the temporary `repo stage cargo` overlay into a workspace-origin cut. A future real producer must bind the held workspace/cut to its own Original, retain this hold through its work, and use ordinary admission and the existing prepared-cut/publisher ownership. The source-only gate does not assert that mounted tests ran. There is no positive q0 source snapshot or corrected compiler receipt currently observed.

Red run `20261211T015532203Z-53518-9vg7k5`; focused stage, successor and acceptance tests `20261211T015656238Z-54760-680c87` passed 30 tests. Actual owned 5f47 checkout was correctly refused against q0 before the callback in `20261211T015656226Z-54761-3cqnrp`. The existing callback hold contract was independently tested in the runner suite; no q0-positive live callback has run. No browser, publisher, build or product source mutation occurred.

## SHA-256

- `bim-stage-binding.mjs`: `e9806d44685d8c984b3a5311dceb30d5465d379f8964cb1f021119f618a7d37a`
- `bim-stage-binding.test.mjs`: `27088fc84881c5c259e2a4030a31c9597d72ac018555c3b5cf8c899d21813baa`
