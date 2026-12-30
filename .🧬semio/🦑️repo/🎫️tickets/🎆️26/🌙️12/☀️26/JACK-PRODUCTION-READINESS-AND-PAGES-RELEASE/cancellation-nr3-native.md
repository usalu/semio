# Cancellation worker preparation regression

The actual nr worker run `20261229T170640824Z-94541-7tq3mu` reached one discovered test and failed at line 98: the first `Outcome` had a checked-out job with zero business steps. Source inspection shows `drive_original` can return `Preparing` or `Pending` before entering the callback, while the worker still returns a physical receipt and `Outcome`. This assertion failed before cancellation; it does not prove a production cancellation defect or a passing fix. The run also detected subsequent root-lock drift during post-check.

The immutable nr3 candidate retains the same production sources as nr and changes only the staged worker test. It receives each preparation receipt and resumes until the first actual business step before cancelling; it allows receipted post-cancel preparation without falsely requiring the hook already ran, while retaining the terminal exactly-once hook and one-business-step assertions. The sibling is likewise advanced through preparation. Its worker test SHA-256 is `9b18a01c52bfb35fd64e89690a8621c292de94ba0ddd17fecca84bfda96ffb58`, versus nr `9427e6c0e5de2f230a4c42ef92ab73fb8f65e9749062629041c9d99df173b17e`; nr3 stage manifest `c992eecf4701e5a6a5d0ac91a97627fce647bb7698fac2b3c874bcb8c900c971`, receipt `8635686d8d9d53d7eeb1a99e5f5563387ae0a5ddf16c20e2eb20bdbbcd15544e`. This test file is present in nt2 and nz2, so those release cuts require rederivation.

The fresh complete-framework lock checker `20261229T191619663Z-55163-jwk1mj` finished successfully with 613 members, 2041 pinned inputs and no findings. Its receipt is `🗑️generated/framework-live-lock-checked-951e892c9e26-nr2.json`, SHA-256 `5fc1a722ff0efe60c656509902c540385bc202b71c4ecce853aff92a233e4760`; it pins framework lock `951e892c9e260172d5a6d5439905c8ed598652a7aea70f29369857bfc61c4501` and root lock `d01da26884ed0a9291876e7285781ccc775ea46664bd44b3249b86c30abe7a99`.

The exact managed command is `repo tools exec --light node -- <ticket>/cancellation-nr3-native-runner.mjs --stage=nr3 --current-lock-cut --verified-live-lock --run --store=isolated`. Its outer run `20261229T191834557Z-60456-3806te` has started and was waiting for stage pool custody at this observation; neither required native test has passed yet. Both exact worker and mounted tests, their physical receipt assertions, and unchanged pre/post source/lock pins remain required.

The ticket-local language-neutral `cancellation-preparation-cases.json` has seven expected preparation, cancellation and rejection vectors. The SQLite model `cancellation-preparation-model.ts` passed them in `20261229T192029526Z-65063-j5e847`. It validates the decision table only and is not evidence that the actual Rust worker ran.


## nr3 native result and nr4 successor

The full nr3 runner `20261229T191834557Z-60456-3806te` invoked worker run `20261229T192026370Z-64786-bdp998`. Its worker test failed because no first business step was reached within 100 receipt/resume turns; mounted was not invoked. This is a failure, not native success evidence.

The fixture used the unrelated turn-loan issued grant `[1,17,8192,65536,9]` for callback work. The original-return source must claim and receive an escrow row before callback; its claim checks the current row-copy allowance and reserves at least three lifetime items. The worker payload-page fixture uses a substantially funded turn grant. This identifies a concrete underfunded test setup, although only a passing native run can confirm it is the entire failure.

The immutable nr4 successor passes a funded turn grant into both worker configuration and caller turns, leaving the explicit zero-item and zero-depth cancellation checks intact. Creation run `20261229T192447895Z-75212-x0sciy` checked all nr3 candidate and live-base bytes first. Worker test SHA-256 `9b18a01c52bfb35fd64e89690a8621c292de94ba0ddd17fecca84bfda96ffb58` changed to `12734a139341ba930cf099f4fe5dface60c89ed35e6704368c96c145093ab377`; nr4 manifest SHA-256 is `82229ec22c1ddc1535b84a499d93237596b36d3100dea9a3f51c1478a6c0d700`; nr4 receipt SHA-256 is `99d7ac7d36d60c2f84bb924c37691c669c20e2972fdc91ac213d7f0143b847be`.

Full retry `20261229T192514567Z-76012-wvp7cp` runs `repo tools exec --light node -- <ticket>/cancellation-nr4-native-runner.mjs --stage=nr4 --current-lock-cut --verified-live-lock --run --store=isolated`. It validates current lock receipt `framework-live-lock-checked-951e892c9e26-nr2.json` before dispatch. Terminal outcome is pending.


The original-return row-copy formula includes two u64s, four u8s, and one usize in addition to the escrow row and optional credit. Even before those extra terms, its fixed contribution exceeds the fixture’s 17-copy-byte grant on supported targets. The claim owner returns non-ready when current copy allowance is smaller than the row, so repeating that grant cannot enter the callback.

The nr4 worker inner run is 20261229T193053768Z-88402-a786hj. Repo acquired pool-0, staged the exact one-test command, and is awaiting Cargo admission (1824 MB needed, 1077 MB spare in the first sample). Neither worker nor mounted result is available yet.

## Revalidated retry

Checker run `20261229T193724993Z-3134-5do9uo` completed with zero findings on 613 members and 2041 inputs; its receipt SHA is `5fc1a722ff0efe60c656509902c540385bc202b71c4ecce853aff92a233e4760`, identical to the earlier receipt. Check run `20261229T193730151Z-3333-rze8p4` revalidated all inputs for `framework-live-evidence-nr3.mjs`. The exact nr4 runner bound that earlier evidence in outer run `20261229T193734850Z-3523-9envpv`; its worker inner run `20261229T193902601Z-6809-k6qd4i` is awaiting Cargo capacity. No native success is asserted. An intervening proof and retry correctly rejected a changing framework manifest, before Cargo started.

## nr4 native failure and nr5 successor

Worker run `20261229T193902601Z-6809-k6qd4i` compiled and ran exactly one test, which failed during child-token cleanup with `child cancellation retirement blocked`; mounted was not run. Earlier business-step and cancellation assertions were reached. The retirement owner walks from the child to its parent, where `close_step` refuses a shared alias. Its `return_alias_step` accepts the matching borrowed root witness, as exercised by existing original worker tests. nr5 invokes that owner operation only after `is_original_alias_witness` matches the caller token, retains the error on `Blocked`, and still requires terminal emptiness.

The nr5 worker SHA is `c3bd2b0adf07ac9c57a765f4e91f64bef4a608c1efc38c56ddc21a944a1c2988`, manifest SHA `05bd757a9a4bf5aea11728625a5291d53862125abbb092c6c843e85ebe3263e0`, and receipt SHA `55311f8e10e418c25e0fce82c929be9d0bfa3f38590360ce3549e6f9f06ccfc7`. Full retry `20261229T194229445Z-15172-7nuhd2` has bound the rechecked lock evidence and is queued for an overlay. Its native outcome is pending.

The first nr5 run `20261229T194229445Z-15172-7nuhd2` and inner `20261229T195849893Z-58671-tgpkgp` were cooperatively interrupted with exit 130 while awaiting capacity and before compilation, to release pool-1 to the canonical lock run. Canonical run `20261229T195821755Z-57608-z1zi15` acquired that pool. The same nr5 command was rearmed once as `20261229T201517037Z-97308-wkry8j`, with identical revalidated evidence; native outcome is pending.
