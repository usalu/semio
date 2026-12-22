# BIM published-emitter contingency

BIM React prototype already admits the three-digest option when an exact retained digest is supplied last. The ordinary command, subject to normal admission and verification, is:

```text
repo dev playground bim react prototype --published-emitter a2dfbd98a0c7569c42cbaa1d59c7edf59b9db63e34201f1080bc23474fd16b16:5480447559da0909989cb1323ac430d83c8405bc061a6a1185473e030f6ea49d:d13168e4b47c514ee09272e48417c947157c13c3f75925ca92c9369142750a57 --source-cut=dbbba4dc02b5d0ff6fff5d4c04168132cd24a6648767545e890130255656e424
```

The binary, receipt and index bytes have those hashes; production request parsing and pinned artifact path selection resolve exactly to group 1091a87fb04e43e54a821d7356cda760c6696fbc8a48264e11970b45a228733f (repo run 20261220T200158454Z-62382-9lr4eb). The actual receipt cwd and manifest are under the held dbbba source root. This is path and content observation, not an actual issued-verifier acceptance.

The production verifyPreparedDescriptorEmitterV1 requires a real issued invocation, prepared component cut proof and opened dependency/compiler/product custody. It checks same checkout, profile and platform, tool and compilation pin, exact receipt and manifest origin, successful Cargo, toolchain input and current observed source and Cargo inputs, then rechecks tool, compilation and proof. This verifier was not invoked independently because no existing read-only route issuing the required proof without preparation was established. The launch must perform it; no claim that the current artifact will pass or that the browser will start is made.

Focused run 20261220T200137519Z-61715-62bh1l passed all nine prepared-pin cases including foreign cut, changed source/Cargo, missing toolchain, wrong pin, forged proof and changed artifact. That combined run also had four failures in other existing tests: one retained-cut fixture mismatch and three prepared-selection tests with undefined playgroundCatalog. No source was changed and the active browser was untouched.
