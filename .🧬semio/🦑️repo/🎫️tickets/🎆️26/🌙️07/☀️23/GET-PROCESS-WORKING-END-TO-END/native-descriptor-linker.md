# Native Descriptor Test Linking

The Process and Demonstrator component manifests name their packages `semio-hub-process-component` and `semio-hub-demonstrator-component`; their unnamed library targets therefore compile as `semio_hub_process_component` and `semio_hub_demonstrator_component`. Their descriptor test links now share the ticket's one-thread Rust LLD lane with the Process editor test. The Process router test later joined this lane as described below; non-test libraries remain on the existing path.

The helper probes SDKROOT, the xcrun SDK, and their installed sibling SDKs in a deterministic order using a tiny Rust test linked by the pinned LLD. If no compatible SDK, toolchain, or pinned linker is available, it executes the compiler without linker overrides. Non-Darwin paths remain unchanged.

The initial lightweight fake-compiler check passed seven selection cases (both component tests, editor test, both router tests, an unrelated test and a component library) plus the missing-linker fallback. It verified the selected linker flags, thread setting and SDKROOT. The full descriptor run is owned by the parent task.

The real Demonstrator component wrapper smoke test began with the incompatible default SDK 27.2, selected SDK 26.5 after probing, linked with the pinned Darwin LLD and one linker thread, and passed. Fake compiler checks also passed when all SDK probes fail, confirming the compiler fallback. Full descriptor reruns are queued separately.

## Process3D Editor Integration Tests

The editor manifest declares twelve integration test targets. On Darwin their invocations use the same compatible SDK and one-thread LLD path only when the Cargo package and manifest directory match the Process3D editor. They also receive `-C strip=symbols` to reduce executable size. Regular library builds and unrelated test targets retain their existing paths.

A real debug Rust test invoked as `process3d_panels_artifact` linked with the compatible SDK 26.5 and one-thread LLD, ran successfully, and measured 754,448 bytes stripped versus 1,032,808 bytes for an unstripped tiny debug test. The fake compiler verified all twelve manifest-declared targets and the library, undeclared-name, wrong-package, and wrong-manifest exclusions. The full workspace rerun is owned by the parent task.

## Process Router Test

The Process router test link was interrupted under memory pressure in `d1202-native-hub-recheck.txt`; `d1202-native-hub-link-warden.json` records the cancellation. Its Darwin test invocation now uses the compatible-SDK, single-thread pinned LLD helper with `-C strip=symbols`. The Process router library and Demonstrator router test keep their original path. A fake compiler verified these three cases and checked both LLD and strip flags.
