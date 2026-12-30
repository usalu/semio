# Release verification blocked

At 04:06 UTC, the canonical verifier accepted the base stdio pair and rejected twelve extension pairs (`20261228T040631320Z-7341-jjmws0`). The missing, mismatched and unsupported pairs prevent the full mounted release from starting.

| Requirement | Current evidence |
| --- | --- |
| Split the stdio owner into composable packages | The authored roster contains thirteen owners. Its source contract and runtime dependency closure passed. Publication accepted one owner pair as of the latest canonical check. |
| Group by manifest tag and operate without restarting | The portable laws and browser fixtures exercised all five named groups. Native membership covers an additional arbitrary tag. The actual mounted React, browser WGPU, and protected native WGPU runs remain pending. |
| Execute and verify the release end to end | The publisher verified its graph and planned the build. Its execution request has stayed in memory admission through the 04:01, 04:04, and 04:06 goal turns. The native Rust test is also still waiting for its 3,207 MB grant. |
| Use the available fleet and native routes | The fleet test submitted on multiple fresh cuts. Worker selection exceeded the divergence-read deadline, and a later placement observation found zero eligible peers. The current watcher remains live. |

During the 04:06 check the descriptor job still held its planning reservation and needed a 2,304 MB minimum for execution. Host admission reported −1,243 MB of headroom, zero idle grants, and zero recorded deadlocks. The read-only local reclamation request `33abe14c565d` expired with ownership unknown (`20261228T040631292Z-7340-2vmiyr`). The canonical descriptor producer's publication must complete before the release gate can continue. The two local jobs and the fleet watcher retain their existing managed handles. The ticket stays open.
