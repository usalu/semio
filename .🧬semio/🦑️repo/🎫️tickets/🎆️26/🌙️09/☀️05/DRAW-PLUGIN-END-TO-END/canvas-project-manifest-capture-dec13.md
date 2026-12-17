# Canvas Project Manifest Coordinator Capture

The supplemental guard for the protected candidate `d9ba43bc8bf22ef5d61b325f40ff9737e40c210a6469ea3512695a474f4ccc7f` used [this path list](canvas-project-manifests-dec13.json). The [capture](🗑️generated/wgpu-mounted-canvas-protected-candidate-dec13-project-manifests-0811-dependencies-peer.zip), SHA-256 `0d9aa163ab4faabfcb2d7321b656f25e48553f8102e93c03e693df3e8ee457e4`, read coordinator snapshot `1797146201066-000000-g1-server` and 124 later events across 19 origins. All 164 candidate guards matched; three supplemental paths were included, no scoped events changed them, and 21 local paths diverged or were unavailable. Run `20261213T081051164Z-98235-gkncu6`.

Python strict JSON parsing independently accepted each captured coordinator blob as an object, rejecting nonstandard constants. The guard verified each blob length and SHA-256 against its effective coordinator record:

| Project | Bytes | Coordinator SHA-256 | Record HLC |
| --- | ---: | --- | --- |
| framework 2d | 2118 | `9a4900eda3dfb887172b9e533b2edd28cdf7205fdec1782be8e9a92a037dcbd1` | `1797002845594-000021-g1-m05` |
| framework pixels | 1367 | `3b6bbe85e5fceeec34e92dda2b45f389166aed50deaaff4f097c6bd7ab01aded` | `1797002620942-000007-g1-m05` |
| framework canvas | 2421 | `12d82df1b6e8dd46a3292607fe6b71f6272a37feaaf40e9bff9bc38bc490a7bf` | `1797002725027-000104-g1-m05` |

For all three local paths, even `lstat` returned `PermissionError: [Errno 13] Permission denied`; direct reading also failed for 2d. The guard recorded null local digests because the paths could not be accessed. Thus preflight’s “cannot be read as JSON” does not establish malformed local contents. Local JSON syntax, actual bytes and equality to coordinator remain unverified. These coordinator records are the effective values at the captured heads, not a guarantee of later changes. No source path, replica, or protected store was modified.
