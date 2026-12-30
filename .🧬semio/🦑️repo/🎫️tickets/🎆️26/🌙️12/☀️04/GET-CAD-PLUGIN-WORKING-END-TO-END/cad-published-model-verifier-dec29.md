# Registered CAD release model verifier

Run from the live checkout root after the registered component owner reports completion.

```sh
repo tools exec --light bun -- "$T/production/verify-cad-published-model.ts" \
  cad /Users/ueli/.l/3f08/c/8b1c3eac17df \
  8b1c3eac17df0b0fbccec017a07a2bfc9bdeb0434601e36d0aafca0d1c7f49f6 \
  7e2179eeaffd10ce6948d2d48a35ccde82f5911e0870f1d68e3530faf49c547a
```

The same cut can be used for all five roster components. Supply the selected component's exact Cargo lock pin and optionally the expected selected generation as the last argument. The verifier locates the canonical model head inside the managed products partition and validates its selected immutable generation from the owner receipt, source evidence, host-guest contract and any actor preparation. It checks the release profile, WASI target, plugin and package IDs, canonical descriptor pair, raw component header, complete streamed byte digest and length. It matches the physical frozen lock and manifest against the model source rows and checks those rows against the genuine managed cut's ledger. The model owner includes Cargo invocation input hashes when deriving these component source rows. It rechecks head and cut identity at the end. The output supplies the raw artifact path and its digest, generation, official receipt path and digest, snapshot and lock identities and native provenance root.

The verifier concerns the registered component owner's raw model output. Finished browser module publication and the static site acceptance gate have their own receipts. A valid model can survive a later browser materialization failure.

The test harness independently assembles the canonical checkout rows, model generation digest and fixture receipts in ticket scratch. Ajv checks the receipt schema as a second implementation. Twenty-four cases pass across CAD Core and Energy, covering valid paths and refusal on wrong snapshot, selected head, physical or recorded lock, artifact digest and header, profile, target, generation, plugin and package. [Fixture run](/Users/ueli/Documents/semio/.cache/f/runs/20261229T181809454Z-71293-ihsg8y/output.log)

A read-only check at 18:17:53 UTC accepted the actual Core cut and refused the absent managed Core model head. No production model was available to verify at that observation. No live descriptor, manifest, artifact or snapshot was changed. [Actual cut observation](/Users/ueli/Documents/semio/.cache/f/runs/20261229T181753358Z-67647-fhwwdd/output.log)
