# Independent V9 Dependency Check

`dependency-proof.py` checks the first Cargo depfile rule, exact target and artifact marker, closed manifest version and entry count, receipt digest and snapshot root, normalized authored paths and SHA-256 contents. Physical snapshot paths that resolve into the live checkout fail even if their bytes match; other outside paths fail unless contained in an explicitly supplied generated or toolchain root. The JSON reports every checked source, exclusion, alias, error, the artifact and depfile SHA-256 values, manifest SHA-256, and the marker. It treats a manifest-absent `.cargo/config.toml` as snapshot-generated and reports that exception.

The Process and Robotic V9 evidence is in `🗑️generated/dependency-proof-process-v9.json` and `🗑️generated/dependency-proof-robotic-v9.json`. Both checks passed against the actual artifact, depfile and marker in the native target. Process has 10,850 unique raw spellings, reduced to 7,903 normalized authored paths; Robotic has 4,860 and 4,303 respectively. Neither had exclusions or live aliases. Both use `acceptance-source-full-d1204-wasi-mesh-v9.json`, source digest `sha256:d0bfa4313d4622d42e923e24167cdc79b2b633abcceb982faf16bed2ba31866f`, and `/Users/ueli/.l/3f08/s/process-acceptance-d1201.manifest.json`.

The language-neutral `dependency-proof-cases.json` fixture and `test-dependency-proof.py` cover escaped spaces, normalized parents, mutation, absent membership, live aliases, a symlink followed by `..` that changes the resolved file, unknown roots, target mismatch, and marker mismatch. They passed via `repo tools exec --light python -- -B <ticket>/test-dependency-proof.py`; Node's independent crypto implementation also matched the fixture SHA-256. The verifier resolves each original path before normalization and rejects a different physical identity or a collision between normalized spellings.

After all three material artifacts and their markers exist, run the following from the repository root. Generated and toolchain roots are limited to the ones used for the existing checks. This command is not evidence that a material build exists:

```sh
proof_ticket='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END'
proof_snapshot='/Users/ueli/.l/3f08/s/process-acceptance-d1201'
proof_target="$proof_ticket/🗑️generated/native/target/wasm32-wasip2/wasm-prototype"
for proof_material in wood concrete metal; do
  proof_stem="semio_s_plugin_process_${proof_material}_component"
  repo tools exec --light python -- -B "$proof_ticket/dependency-proof.py" \
    --artifact "$proof_target/$proof_stem.wasm" --depfile "$proof_target/$proof_stem.d" \
    --marker "$proof_target/$proof_stem.wasm.build-start" \
    --receipt "$proof_ticket/🗑️generated/acceptance-source-full-d1204-wasi-mesh-v9.json" \
    --manifest "$proof_snapshot.manifest.json" --snapshot "$proof_snapshot" \
    --live '/Users/ueli/Documents/semio' --cwd "$proof_snapshot" \
    --generated "$proof_ticket/🗑️generated/native/target" --toolchain '/Users/ueli/.cargo/registry' \
    --output "$proof_ticket/🗑️generated/dependency-proof-${proof_material}-v9.json" || break
done
```

This verifies the depfile and bytes observed at check time; it does not independently establish what the compiler read earlier, prevent a concurrent mutation, cryptographically bind the aggregate receipt digest to the separate manifest, or attest generated/toolchain contents. The marker is a receipt association, not proof of artifact production. Persist the manifest and receipt alongside the evidence if independent later reproduction is required.
