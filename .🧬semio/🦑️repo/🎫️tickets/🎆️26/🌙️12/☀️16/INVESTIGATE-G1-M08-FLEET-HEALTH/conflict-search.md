# Additional Lost-Directory Search

Hashed 1 files of matching sizes under the local lost directory.

- `07edf50fab6055ecb6c8aa454dfb044a68a5ff078ccaefbb5e552c6d94115e00`: []
- `1ae66bf437f6531e6008ef4f284dd2ce1725a5e0f10911541dcf6b1ad364c10c`: []
- `1c121d67faf7fe9b13f70cf609b2bfdc294df83ce21dac35336a4518b757ed72`: []
- `37b697c625ddf3d5824718d6030560415f996be286eb9e11568ec96787e8adb1`: []
- `8bab059c74ad0fdb1fa38bc51e1c044447fb54c359e9e774cca135dd5d0299cd`: []
- `8c5f37f86196c921fd34a3a67d71a19b4a5ea7a121224ae8dbfaf7044c68ec90`: []
- `9d799dad527fcbb7addca3a2a1383d509c54f3a4d4457c0eaace149fc85c676e`: []
- `a4e9923cc5a19d72f2a586b0f77eae9b7591e35c0d4305a6a6b4d809377a75a3`: []
- `b8bf7469d6c1c2d60adcbf15c8a09cdc2e57fb80ac13c6c7cbef206336e9d984`: []
- `bc8613019c315726de6b790bc0fab8c420cf8e4f0825846ec73062d568a3dc99`: []
- `cca2a32b8279204b6a736fc49db4a7f3b2b3e95e94a49f0882c0c2895f604d0a`: []
- `e039ebb03497b6108bee8b187abba828e0ecd150d0aa66c35ef879076551dc28`: []
- `e9710e8473fdc5965b5a20657688596ca6d091ff1e06ef824069602d448765e5`: []
- `ef598ccf767e143083f323556b07f5c34c0da6f5a825a778883f04c356461cf2`: []

The repository conflict recovery command also reported no stored content for the first digest (`b8bf7469d6c1c2d60adcbf15c8a09cdc2e57fb80ac13c6c7cbef206336e9d984`); no recovery file was produced. Other copies have not been ruled out.

The fleet mesh reached g1-server and read the current csv Cargo.lock. Its reported SHA-256 was `28371e5a6646d47fa3c5f9f990cc8c48ce44117435beea9771fb08c2e196fd00`, different from the historical `b8bf7469d6c1c2d60adcbf15c8a09cdc2e57fb80ac13c6c7cbef206336e9d984`. This is a current-file check, not a search of server history.


At 18:17 a read-only fleet gate request obtained g1-m13's current versions of the three native-build shard paths with unavailable historical conflict digests. All three returned bytes matched their reported SHA-256, but none matched the historical digest. This checks only the peer's current files, not its history or retained files. The replica remained live with 83,870 incoming paths; its reported lost count had risen from 1,362 to 1,364, which requires a fresh preservation audit after convergence.


At 18:42 a read-only check of the oldest listed g1-server snapshot showed a JSON manifest of paths, digests, sizes and operations, not embedded file contents in its inspected prefix. The checked server snapshots and g1-m13 snapshots are later than the historical conflicts. This does not exhaustively search other stores or prove that a digest is absent, and a manifest reference would not by itself recover missing blob bytes.


At 18:46 compared all 14 unverified historical digests against the completed 1,207-file retained inventory without filtering on size; none matched. This expands the local lost-directory check to the complete inventory at its capture time, but does not search other hosts, unrelated local locations, or later changes.
