# Funded Callback Writer Control

The funded stage and mounted verification callbacks now receive two controls. `issuance` is the exact original parent reservation issuance required to read its policy. `control` is a short-lived real descendant of the sibling writer and can authenticate its proof. The callback checks use that scoped control, while the parent rechecks still use the original issued reservation control.

The runner chooses the descendant branch when the issuance and writer are related and rejects a different branch that would drop an issuance restriction. A restriction-free sibling can share the original signal, but the callback still receives a real writer descendant. The callback control and its check expire when the routed operation settles.

The focused run `20261217T094903292Z-47113-kqjr1t` passed eight tests with 212 assertions. The neutral corpus exercised genuine SQLite writer leases, both ancestry orientations, restriction-free siblings, a rejected restricted branch, and control expiry while the underlying writer remained live. SQLite independently checked test admission and verified that a competing exclusive transaction was blocked. The persistent command module loaded in `20261217T094903293Z-47112-s56qbu`. No Native lifecycle operation ran.

```sh
SEMIO_TEST_ARTIFACT_DIR="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated" repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts' --test-name-pattern 'issues an exact scoped funded writer control|bounds mounted funded verification|recovers a durable staged receipt|verifies funded staged receipt ownership|stages the original funded sibling|orders the actual funded transaction|traces original request|requires actual entered physical completion'
```
