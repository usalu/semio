# Captured Owner Discovery and Layout Build Admission

The broader Layout typecheck stopped before checking TypeScript because actor type generation could not infer its build owner. The resolver reported that a captured walk farm required its exact registered deriver. The default discovery worker was passing both a registered name and an absolute module path. Under a sealed source cut that path belongs to the captured implementation, while the declared workspace root belongs to the caller. The two paths differ even though the captured worker owns the correct registered deriver.

Both ordinary and heavy owner discovery now pass the registered deriver name when using a captured executable. The child resolves the name inside its own captured source. File-backed discovery still passes its module path. Captured custom modules retain the existing exact-registration refusal.

The sealed walk farm suite passed 11 tests on source `13af45c47217`, including the captured child argument, refusal of a foreign module, and the unchanged ordinary file-backed path. The before-fix test lacked the owner binding used by the new regression fixture. The earlier real build failure appears in the prior bootstrap typecheck output. The actual actor type generation retry is queued behind the managed install.

Rust separately passed the closed release-event journal fixture in `20261212T232905642Z-4399-jswe62` and the real Products charge projection of the shared release fixture in `20261212T233037119Z-5888-gzy3ce`. The managed installer reached source capture on `13af45c47217` and is waiting for memory admission. An isolated old-generation native reader control is in flight. Its paired positive probe needs the newly installed executable.

A read-only check at 23:32 UTC confirmed the original Products State backing is present at 1,073,782,784 bytes. The destination acceptance and source release markers are still absent. The native and signed Layout journeys remain pending.

## Installed reader gate

The installer captured its source, admitted the release build and passed the Native Cargo source walk into compiler execution. At 23:38 UTC it had reported 141 distinct compiler artifact targets without an observed compiler error. The latest graph retry reached the graph slice and was waiting for host memory. The capacity service showed active installer, actor and Cargo grants.

The private native replay probe is being qualified with the old executable. That executable embeds a different storage schema, so the negative control needs the exact historical declaration before its native ingress can observe the released event. Runner environment inherited from the fixture can also prevent the native CLI from admitting a private run. The new executable will be checked against the released journal after publication.

See the [installed replay audit](INSTALL-AND-REQUOTE-REPLAY-AUDIT.md) and [mounted Layout verification plan](NATIVE-LAYOUT-VERIFICATION-PLAN-2026-12-13.md). The existing live source is still present, and release is pending the compatible generation.
