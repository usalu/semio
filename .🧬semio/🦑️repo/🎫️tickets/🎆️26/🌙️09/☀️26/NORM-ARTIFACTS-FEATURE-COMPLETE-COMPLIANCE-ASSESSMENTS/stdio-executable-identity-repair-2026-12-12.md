# Stdio Executable Identity Repair

Energy's prototype closure at snapshot `0ea79e7c1e1d` failed with E0599 in stdio contract assembly: `ArtifactExecutableIdentity::named` no longer exists. The live assembly had the same call. The active Materials log had no compiler diagnostic when inspected.

Native codec capabilities now use their codec factory function address. IDML mutation capabilities use the shared `ColdMutation::diff` implementation address. The bundled-definition assembly test uses an actual test function. The obsolete string-based constructor was removed.

Static checks confirmed the three function-address bindings and absence of the removed calls in the changed files. No Cargo build was started to avoid duplicating the active component/native closure; compile and runtime verification remain pending in the coordinator's fresh capture.
