# 🚧️ Why builds go past `repo cargo` (g1-m06 sourcing, g1-m18 raster)

Read on 28 December: the raster and sourcing tickets with notes of the last ten days, the open blockers of g1-m06 and g1-m18, the guards' records. No note says "we use plain cargo because …"; the link between an obstacle and the way round is concluded.

| # | Obstacle | Evidence | Who could remove it |
|---|---|---|---|
| 1 | **Waiting for memory, then giving up.** A release pass ended after 69 minutes with 822 finished units because one admission took more than 120 s; two exact Rust tests waited for 2,112 MB that never came; `repo test-file` ended with 75 after 300 s of waiting for a 2 GB tool build | `raster-release-verification-2026-12-26.md:140`; blockers g1-m18-982, g1-m18-1173 | lean-builds (gate) |
| 2 | **Idle services hold the memory.** Each AI session keeps 911 MB for a `dev mcp stdio os` that uses about 240; reported 15 times from nine machines | blocker g1-m18-911 | owner of the gate and of the MCP start |
| 3 | **Test programs are too large to link.** Two raster test targets are over the limit and are refused; one link needs about 4 to 6 GB, and the memory does not follow the size of the test. The gate did not count the linker as of 23 December; a repair is described there, its state on live is not checked | `second-build.md:165`, `notes-tests-memory-2026-12-23.md`, `notes-admission-owned-peak-2026-12-23.md`; seen on g1-m06 tonight | lean-builds |
| 4 | **The compiler volume is full although the Mac has room.** 11.5 GiB image, 2 GiB reserve, waits of 707 s and more; old units in it are never cleared | `raster-release-verification-2026-12-26.md:140-198`; blockers g1-m18-1005, g1-m18-849 | remote-cache-exec / native-build |
| 5 | **A second checkout cannot build.** It needs a compiler image of its own, refused below about 22.8 GiB free, and a dependencies image of 28 GB | blockers g1-m18-1226, g1-m18-904 | remote-cache-exec |
| 6 | **The tree changes during a build.** So raster compiles in frozen copies (`~/.l/raster/check`, `~/.l/raster/second`) before it lands | `second-build.md:27-71` | fast-landings / change-sets |
| 7 | **`repo cargo` refuses every run when the tool list changes by one path** ("stale-binary-contract"), six machines, g1-m06 among them | blocker g1-m15-421 | next binary |
| 8 | **macOS guards the Documents folder** and stalls the start of our tools; the report asks for a checkout outside of it. That would explain `~/t/s26` on g1-m06 (concluded) | blocker g1-m06-203 (20 December, sourcing) | user (macOS permission) or tools |

g1-m06, sourcing besides: attempts 25 to 27 to start its playground failed at the admission of 3,840 MB (blocker g1-m06-189, 20 December).

**Not found:** any note about `~/t/s26` or about the command of tonight; the sourcing tickets have no newer text than 21 December. `~/.l/raster` has no figure of its own in g1-m18's records.

## How many it hits (28 December, about 02:20)

From the blocker events of all machines: the reports that fit an obstacle, with everything marked as their duplicate. Lower bounds: chosen by hand, and not everybody reports. People cannot be counted, only reporting sessions.

| # | Machines | Sessions | Reports | Last report |
|---|---|---|---|---|
| 1 waiting for memory | 11 | 18 | 16 | 27 December |
| 2 idle services | 14 | 26 | 26 | 25 December |
| 3 linking | 3 | 3 | 3 | 27 December |
| 4 compiler volume | 6 | 8 | 7 | 26 December |
| 5 second checkout | 2 | 3 | 3 | 27 December |
| 6 tree changes | 6 | 8 | 5 | 28 December |
| 7 registry refusal | 9 | 11 | 11 | 24 December |
| 8 Documents folder | 1 | 1 | 1 | 21 December |

Three reports with their duplicates (g1-m15-413, g1-m10-874, g1-m14-675) belong to both 1 and 2 and count in each.

**Order by the main session (28 December):** 2, 1, 3, then 7 with the next binary, 4, 5, 6. Number 6: change-sets (g1-m17-310), fast-landings for frozen copies (`repo stage cargo`).
