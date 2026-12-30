# Focused Rust verification on the fleet

The remote-only request targeted the Layout alignment unit file and the editor integration cases containing the navigation coverage. None of the requests reached a compiler or ran a test.

| Worker | Admission result |
| --- | --- |
| g1-m03 | Replica catching up |
| g1-m08 | Replica catching up |
| g1-m14 | No scheduler registration |
| g1-m16 | Generation promotion refused because the native image detach command imports a missing census module |
| g1-m11 | Accepted the upload, then the scheduler declined execution because the host was absent |
| Automatic selection | No eligible worker had the required 1,536 MB of headroom. The second attempt reported at most 927 MB. |

The local release had priority over any local test. The remote-only test wrapper requested local launch capacity, so it was cancelled before it started. The admission blocker is recorded as `g1-m17-438`.
