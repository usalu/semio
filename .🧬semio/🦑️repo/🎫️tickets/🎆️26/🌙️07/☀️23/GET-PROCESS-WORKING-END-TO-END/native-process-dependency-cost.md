# Native Process Dependency Cost

The three active native Cargo gates share some geometry code and exercise different scopes. Their identical-looking wait logs did not identify the same dependency roots. This audit used the original frozen manifests and lockfiles, actual Cargo command lines, and the compile announcements from the three live logs.

| Gate | Direct source evidence | Actual compile announcements for the media families |
| --- | --- | --- |
| Editor History, source 3a5e0de59037 | Editor has the full stdio Semio registry as a normal dependency. Its app uses SemioMembers as the associated member type. The mounted test harness also constructs the real app with that same registry. | 7 audio, 6 video, 8 animation and 8 B-rep crates observed. |
| Kit capability replay, source acdd0c75653b | Kit has a normal dependency on the Process model and a dev dependency on Process inferences. Inferences normally depends on stdio Semio B-rep. The model's edge to the complete Semio registry is a dev dependency. | 6 B-rep crates observed. Audio, video and animation had no compile announcements at this check. |
| Concrete registrar, source de593f3f9f96 | Concrete normally depends on the Process model, which normally depends on stdio Semio B-rep, stdio STEP and the B-rep engine. The full audio, video and animation registry has no reachable package path in the Concrete lock. | 5 B-rep crates observed. Audio, video and animation had no compile announcements at this check. |

The locked package paths are retained under full-d1203-native-lock-reachability.json. Lock reachability can include development edges that the selected Cargo test never enables. In particular, the static Kit path through the model's dev dependency cannot attribute any media build to that test. The ancillary exact native unit-graph probe was retired before admission once the capability Cargo process exited. Its resolver depends on the identities of the running Cargo processes. The locked-manifest and actual compile-announcement evidence remains available.

The first useful architecture pilot is to separate the typed member interface needed by the Editor from the complete registry's concrete composition. Preserve the actual production registry for full mounted and archive transport tests. Give native feature laws a real product entry point with only the declared dependencies that their target needs. Compare the exact selected graph, compile peak and warm rerun before and after the pilot. For geometry, measure whether model-only operations can depend on stable B-rep and STEP data contracts while the existing shipped codec and geometry runtime remain the registered production implementations. Preserve replay of the same capabilities and import formats. There is no safe manifest-line deletion from the sources inspected here.

[Current acceptance record](full-feature-acceptance-2026-12-03.md) · [Development-speed roadmap](development-speed-roadmap-2026-12-03.md)
