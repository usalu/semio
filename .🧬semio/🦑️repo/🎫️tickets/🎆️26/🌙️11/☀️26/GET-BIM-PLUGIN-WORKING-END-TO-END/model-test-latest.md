# 🧪 Model Workspace Test Cycle 53

- started: 11-28 08:08, ended: 11-28 08:47, bless: 0
- exit: 1
- ok binaries: 0, failed binaries: 0, failed tests: 0

## Compile errors
```
139492:error: could not compile `semio-s-artifact-bim-model-gestures-tests` (lib test); 36 warnings emitted
139493-
139494-Caused by:
139495-  process didn't exit successfully: `/Users/ueli/Documents/semio/.cache/b/r/m/u/bin/rustc-wrapper-3257cac8f967f6d2 rustc --crate-name semio_s_artifact_bim_model_gestures_tests --edition=2021 '🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🔬️u
139496-warning: build failed, waiting for other jobs to finish...
139497-warning: `semio-s-artifact-bim-model-bim` (lib test) generated 84 warnings (84 duplicates)
139498:error: could not compile `semio-s-artifact-bim-model-bim` (lib test); 84 warnings emitted
139499-
139500-Caused by:
139501-  process didn't exit successfully: `/Users/ueli/Documents/semio/.cache/b/r/m/u/bin/rustc-wrapper-3257cac8f967f6d2 rustc --crate-name semio_s_artifact_bim_model_bim --edition=2021 '🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🦀️.rs' --error-
139502-[unit-cache] unit semio_s_artifact_bim_model@semio_s_artifact_bim_model|host|prototype|- peaked at 5741 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio_s_artifact_bim_model@semio_s_arti
139503-[repository:command] still running after 2223 s
139504-warning: `semio-s-artifact-bim-model` (lib test) generated 4 warnings (1 duplicate) (run `cargo fix --lib -p semio-s-artifact-bim-model --tests` to apply 3 suggestions)
```

## Infrastructure
```
13620:warning: a `-j` argument was passed to Cargo but Cargo is also configured with an external jobserver in its environment, ignoring the `-j` parameter
72660:[admission] unit semio_framework_onboarding is held back: it needs about 1536 MB, the host has 5390 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit semio_framework_onboarding wird zurückgehalten: sie b
72758:[admission] unit tokio_macros is held back: it needs about 1536 MB, the host has 5390 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit tokio_macros wird zurückgehalten: sie braucht etwa 1536 MB, der Hos
74683:[admission] unit semio_framework_manifest_contribution is held back: it needs about 1536 MB, the host has 5316 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit semio_framework_manifest_contribution wird 
74695:[admission] unit semio_framework_action_bus is held back: it needs about 1536 MB, the host has 5316 MB available with a margin of 2458 MB (warden level calm); waited 2 s / Einheit semio_framework_action_bus wird zurückgehalten: sie b
86554:[admission] unit semio_plugin_retained_command is held back: it needs about 1536 MB, the host has 4937 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit semio_plugin_retained_command wird zurückgehalten:
140978:Internal error: [warden] the build cannot finish: the host warden cancelled 2 of its processes to keep this machine from running out of memory
```

## Failures
