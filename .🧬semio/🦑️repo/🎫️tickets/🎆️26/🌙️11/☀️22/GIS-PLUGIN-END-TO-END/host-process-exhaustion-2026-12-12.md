# GIS Verification During Host Process Exhaustion

The retained GIS3D run on `f7d934962919` published its Surface and Editor packages. The published Surface WASM accepted the rectangular-grid fixture, as recorded by `20261212T133223912Z-79537-sq9zm0`. The prototype package in the generic slot still refused the fixture. The retained build then exited 1 in the NodeGraph Cargo stage before it could serve the Playground. The captured terminal tail contains warnings and the final wrapper error. It does not establish the underlying Cargo failure.

The signed Studio supervisor `20261212T100616222Z-4713-t06xwq` also exited 1 before readiness. It had compiled at least 1,825 Cargo artifact rows at the last successful log check. The signed log could not be opened again because the host refused process creation. The shell, repository CLI, repo MCP, and Node diagnostic runtime all returned `Resource temporarily unavailable (os error 35)`.

The two current source snapshot holders were still alive after the failed builds. I released the older Map reference holder to make process slots available. The retained Terrain cut already contains the same verified Surface binary. Earlier Map verification and local recovery copies remain available. No replica join, Git index write, journal edit, or source overwrite was performed.

The [verification record](gis-verification-2026-12-10.md) records the successful physical Map, Terrain contour, archive, and NoData checks and the remaining browser work. The [convergence record](coordinator-convergence-2026-12-11.md) records the offline replica and verified recovery copies. The GIS goal and ticket remain open.

## Host Recovery

Repository startup worked again at 17:36 CET. The current kernel reports a boot at 16:51 CET and the bounded process sample found 691 processes and no zombies. The signed log can now be read and confirms an operating-system EAGAIN while spawning hdiutil, after 1,828 compiler artifacts. The retained NodeGraph wrapper failure still needs a complete retry log to identify its underlying cause.

Both exact retained cut roots initially appeared absent after recovery and subsequently became accessible. The current published Terrain route started and announced its official loopback address. The small and maximum browser completion comparison was queued for its normal capacity grant. The existing Nx journal still has 464 rows, including 94 namespace-created events. No journal edit or migration was performed.

The replica daemon is running after handover. The read-only status showed 773,631 incoming events and an unresolved shared-source trust record. This check supplied no evidence that a replica adoption would preserve local staged work. Fleet status still shows no ready or idle worker.
