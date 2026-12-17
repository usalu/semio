# Persistent Funded Mounted Verification

The optional verifier runs in `openPersistentNativeImageBodyV1` after the creator’s owned kernel inspection proves the exact backing, mount root and device and after its command operations drain. The callback runs before the Native receipt is written and before reader acknowledgement. It receives the issued reservation and request, the original sibling proof and a frozen observation of the backing, mount root, kernel device, device number and staged receipt digest.

The runner requires successful fresh staging and the exact detached digest before it calls the verifier. It accepts one invocation, limits proof checks to the protocol budget and expires the callback check when verification settles. It checks the original parent before and after the callback. The persistent creator checks its still-live sibling writer, exact mounted root identity and staged file identity and bytes on both sides. Callback failure follows the existing pre-handoff physical rollback. The callback does not receive a Native receipt or compiler selector publication operation.

The route is opt-in through `withPersistentNativeFundedChildStorageV1`. Its existing stage-only path, ordinary opens and recovered maintenance opens do not invoke the mounted verifier. The platform-neutral funded factory and compiler call sites do not yet forward this callback.

Seven focused tests passed with 165 assertions in `20261217T094425494Z-42954-2du7x8`. Fake observations exercised exact and foreign digests, callback rejection, loss of the parent, mount changes, the check budget and expiry. SQLite independently checked admission and the source order fixture verified the hook runs before publication and handoff. The persistent command module loaded in `20261217T094342323Z-42223-16nhvr`. No live image lifecycle operation ran.

```sh
SEMIO_TEST_ARTIFACT_DIR="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated" repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts' --test-name-pattern 'bounds mounted funded verification|recovers a durable staged receipt|verifies funded staged receipt ownership|stages the original funded sibling|orders the actual funded transaction|traces original request|requires actual entered physical completion'
```
