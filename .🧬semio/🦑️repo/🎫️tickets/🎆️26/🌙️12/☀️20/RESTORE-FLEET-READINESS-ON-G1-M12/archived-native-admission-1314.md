# Complete archived-branch comparison and native overlay boundary

## Staged paths

The targeted subtree pass completed the archived projection for all 6,573 staged paths against worker Git tip `50d29c53c111ca25e3ad8cdd60aba3915e9b435d`, root tree `0f2206291eb975a6c5df0d1199baa532476b6018`. It reused 5,583 exact results and resolved the remaining 990 using complete Git trees whose object IDs were independently reproduced. The archived path matches the checkout base on 5,623 paths, matches the staged entry on one and differs from both on 949. The staged index remained at its preserved digest.

The exact, ancestor and descendant comparison found 872 affected paths in the saved held queue. All 872 were already covered by the pinned 2,545-name exclusion. This completes the archived Git comparison for the selected staged index. The archived branch and live fleet journal have separate provenance.

| Check | Run | SHA-256 |
|---|---|---|
| Final projection | `20261227T130844289Z-26065-a39fc7` | `95e5263689c5d277b3abbaeb1b2af78f242251cf0580fd34a022761a72fade3c` |
| Independent Node counts and prior record agreement | `20261227T130941387Z-32557-r87nya` | Reports in run |
| Held queue exclusion comparison | `20261227T130941387Z-32558-578hd5` | `b721f5f513ad7a958729b94e848b8a790b69acc0135ac1607680fa2cea78e51c` |

## Native overlay

Of 17 overlay preimages, nine matched the archived Git entry and eight differed. Two paths have an independent staged index variant. Four overlay paths intersect the held queue and three are already in the existing exclusion scope. The remaining path is the fleet-status worker reader's `Cargo.toml`. Its current 1,527 bytes, the archived Git object and the held g1-server `put` named by HLC `1797942495629-000000-g1-server` agree. Its SHA-256 is `9a06662aaf0edc061a13eb188bd247c55b5acabfd4f3f8e6d0076be30300f2c7`. The held event and local register share content while carrying different HLCs. Activation of the candidate's new manifest bytes must account for the existing queued event. No live exclusion or event was changed.

The exact eight archived source blobs were read through the authorized hosted Git library. Their Git object IDs and 1,193,079 total bytes were verified. A line-span comparison and independent Git scratch merge both found seven clean paths and one overlapping path. The overlap is the roster deadline and digest boundary in `why-not-ready/🦀️.rs`. The archived version lacks the current fallible roster deadline API at that boundary, while the candidate relies on it. Selecting either side of the text conflict automatically would lose a relevant change. The archive comparison therefore produced no combined deployment overlay. The older archive remains Git provenance, and a live authenticated source cut is still required.

| Check | Run | SHA-256 |
|---|---|---|
| Exact overlay and index projection | `20261227T131058450Z-40255-ynan01` | `643d95b75c0f9ca6bf9c4073612864b51d5d71575493e759827b9f197c087e60` |
| Exact held manifest lookup | `20261227T131129835Z-44071-9nju01` | Recorded above |
| Line-span comparison | `20261227T131214674Z-47944-6bo6mu` | `0dc016de023ee489b0093504c2b4a19750d70a4e638e66b31bb4c62299fa41f0` |
| Independent Git scratch merge | `20261227T131306722Z-51066-hdv5bf` | `ab535fa9839688c4a39f701886f7ec35aa9128d13b2941cc112c1b0829db1b51` |

## Production admission

The [accepted checkpoint bootstrap seam](accepted-bootstrap-seam.md) passed five signed synthetic integration cases with independent result verification. Revocation refused or rolled back the scratch bootstrap at the tested boundaries. The test selector is process-local. Production still lacks the durable authenticated accepted-cut producer and an authority boundary the Rust supervisor can consume. A scoped fleet generation observation yielded no qualifying receipt.

The latest local heartbeat still came from PID 8288. The scheduler listed 15 registered workers and none under g1-m12, with no retained-lane property. Disk remained hard at 12,369,510,400 bytes free. The hold and Git refs remain unchanged. No remote write, admission, native deployment, or live patch application was performed.
