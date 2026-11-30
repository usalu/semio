# 🧪 Model Workspace Test Cycle 68

- started: 11-29 07:17, ended: 11-29 08:06, bless: 0
- exit: 1
- ok binaries: 0, failed binaries: 0, failed tests: 0

## Compile errors
```
133304:error: could not compile `semio-s-artifact-bim-model-gestures-tests` (lib test); 36 warnings emitted
133305-
133306-Caused by:
133307-  process didn't exit successfully: `/Users/ueli/Documents/semio/.cache/b/r/m/u/bin/rustc-wrapper-1de586633b873d5a rustc --crate-name semio_s_artifact_bim_model_gestures_tests --edition=2021 '🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🔬️u
133308-warning: build failed, waiting for other jobs to finish...
133309-[unit-cache] unit semio_s_artifact_bim_model_coordinate_tests@semio_s_artifact_bim_model_coordinate_tests|host|prototype|- peaked at 6264 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio
133310-[unit-cache] unit semio_s_artifact_bim_model_families_tests@semio_s_artifact_bim_model_families_tests|host|prototype|- peaked at 5770 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio_s_a
```

## Infrastructure
```
3776:warning: a `-j` argument was passed to Cargo but Cargo is also configured with an external jobserver in its environment, ignoring the `-j` parameter
120127:[unit-cache] Unit semio_s_artifact_bim_model_quantities needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
120129:[unit-cache] Unit semio_s_artifact_bim_model_quantities compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
120140:[unit-cache] Unit semio_s_artifact_bim_model_quantities needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
120142:[unit-cache] Unit semio_s_artifact_bim_model_quantities compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
131476:[admission] unit semio_s_artifact_bim_model_utilities_tests is held back: the host warden is at level guard (8586 MB available, it needs about 896 MB); waited 94 s / Einheit semio_s_artifact_bim_model_utilities_tests wird zurückgeha
131477:[admission] unit semio_s_artifact_bim_model_gestures_tests is held back: the host warden is at level guard (8586 MB available, it needs about 256 MB); waited 4 s / Einheit semio_s_artifact_bim_model_gestures_tests wird zurückgehalte
131478:[admission] unit semio_s_artifact_bim_model_families_tests is held back: the host warden is at level guard (8586 MB available, it needs about 256 MB); waited 4 s / Einheit semio_s_artifact_bim_model_families_tests wird zurückgehalte
131617:[admission] unit semio_s_artifact_bim_model_v1 is held back: the host warden is at level guard (8586 MB available, it needs about 977 MB); waited 0 s / Einheit semio_s_artifact_bim_model_v1 wird zurückgehalten: der Host-Warden steht
133324:Internal error: [warden] the build cannot finish: the host warden cancelled 1 of its processes to keep this machine from running out of memory
```

## Failures
