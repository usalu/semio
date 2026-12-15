# BIM Acceptance Run 0130

Playground: http://127.0.0.1:57788 (not restarted). Evidence: `🗑️generated/acceptance-0130/` (`run.sh`, `house.out`, `house2.out`, `all.out`) and `🗑️generated/acceptance-1797240557537-d0df467d/`.

## Inputs
- Source root: `/Users/ueli/.lv/o/3f08/c/e15de2209c1f` (the `cwd` of the provenance receipt).
- Provenance: `.cache/b/r/m/components/runs/wWnBlOV/r/provenance/cargo-unit-provenance-release-bb3fae623633c0156ac88c351445ba59.json`. Its `semio_hub_bim_component` artifact sha256 and stagedSha256 equal ce0a7d16... The file's own sha256 is 928b9598..., not the receipt's `provenanceSha256` 4b11d74c...; no file under `.cache` hashes to 4b11d74c.... The runner does not compare these two values.
- `--source`: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🦀️.rs`, a changed-input stand-in taken from the sources record. No prior ticket documents which `--source` was used.
- `--ifc-reader installed` needs `PYTHONPATH=.cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages`. Without it the oracle fails with `No module named 'ifcopenshell'`.

## Run 1: `--scenario house`
- Passed: the provenance, digest and source checks. The publication-before verdict was `current`. The served receipt and manifest matched.
- Passed: the browser smoke. The editor rendered World, Plan, Section and Schedule, the viewer mounted, and `Family-House.ifc` was downloaded.
- Failed: the IFC oracle, because the installed Python had no `ifcopenshell` (my invocation lacked `PYTHONPATH`). This is not a BIM defect. The runner stopped there.

## Run 2: with PYTHONPATH, `--scenario house` and then `--formats all --keep-going`
- Not executed. Both commands failed at `repo` startup, before the runner started:
  `SyntaxError: Export named 'retryArtifactCompilerTempfailV1' not found in module .../🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts`.
- Cause: another machine is mid-refactor. That `tempfail/🟦️.ts` was rewritten at 01:30:33 PST, during my first run. It no longer exports `retryArtifactCompilerTempfailV1`, `AdmissionTempfailErrorV1`, `TempfailFactsV1` or `ADMISSION_BOUNDS_V1`. The function exists nowhere in the repo now.
- Still importing it: `component-pass/💾️storage-gate`, `wasm-build/🔌️provider`, `plugin/🏗️build/🧩️driver-stages` and the tempfail tests.
- Every `repo` command fails until that refactor lands. I waited about 15 minutes with no change. This is not a small obvious fix, so I did not touch it.

## Verdict
- House Viewer: not run separately. The house scenario passed its viewer step.
- House (IFC): the browser and export step passed; the oracle result is pending.
- Office, Demo-edited and the GLB, gbXML, SVG, BCF and PDF formats: not run.

To resume, run `🗑️generated/acceptance-0130/run.sh --formats all --keep-going` with `PYTHONPATH` set as above, once `repo` starts again.
