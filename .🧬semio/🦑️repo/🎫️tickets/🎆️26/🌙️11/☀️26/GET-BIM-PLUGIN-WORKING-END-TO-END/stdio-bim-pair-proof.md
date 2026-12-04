# Stdio BIM descriptor and runtime proof

After the canonical descriptor writer completes, from the repository root run:

```sh
repo tools exec --light bun -- '<ticket>/stdio-bim-pair-check.ts'
```

The strict registry verifier checks canonical pack encoding and JSON/pack semantic agreement, and the script checks the exact four hosted tuples against the language-neutral test fixture. It rereads both owner files after the check. For a selected published model artifact with a separately verified intended source digest, add `--artifact '<model-artifact-dir>' --source-digest <64hex>`: the script additionally compares pair bytes, receipt identity and semantic/source digests, and streamed Wasm digest and size. This checks consistency with the supplied receipt; it does not authenticate the receipt or establish live-source freshness on its own.

Run the `registered_surfaces` and `ifc_round_trip` targets under the original source-bound Cargo route in `codex-stdio-describe-preflight.md` on a fresh cut containing the updated test fixture and regenerated descriptor. The existing runtime-to-descriptor exact comparison now also checks the runtime set against the independent four-kind fixture, so a shared omission cannot pass. Require four and two passing tests, respectively. A fresh dry run resolved both files to the same host Cargo owner, `semio-hub-stdio-bim`. Once the canonical pair is verified, use one source-bound `repo cargo` invocation with both `--test registered_surfaces --test ifc_round_trip` selections. Confirm its fresh capture contains the verified JSON and pack before accepting the two test results.

Verification without publication: the script `--self-test` accepted a synthetic canonical pair and rejected missing, duplicate and mismatched cases. Ajv validated the fixture schema and rejected missing, duplicate and unexpected-property examples. Pinned rustfmt parsed the Rust test. The still-old live owner pair was correctly refused by the strict verifier for mismatching JSON and pack. No Rust build was run.
