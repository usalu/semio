# XLSX release entry in the shared variant registry

The first retry containing the graph streaming changes captured 28 variant declarations and 16 sites. Its physical reference audit found one missing input among 109 distinct paths, the declared Stdio XLSX release Vite entry (`20261228T062350726Z-82635-jhox4i`). The path was absent from the capture and the live tree. The live publisher closure check reproduced ENOENT on the same entry (`20261228T062503107Z-86375-4g10uz`).

The development and release configurations already share `createXlsxViteConfig`. I added the declared release entry with the version of `createFrameworkOsDevConfig` from the framework's release owner. The new file was created exclusively and has SHA-256 `a42fa7e056e65507fc2aeb3a2ae7f849e91255ecaa7bfd96fbfb13d71ba498a6`. The real module loaded as the expected configuration factory (`20261228T062537708Z-88471-8holeb`). The publisher, BIM site, and XLSX site suites passed 48/48 (`20261228T062615754Z-90708-q9x2p4`). The independent live BIM React link check passed across 2,426 modules (`20261228T062350731Z-82636-pc9kby`).

The retry with the incomplete capture was canceled before it received its run reservation. The replacement managed release is `20261228T062556233Z-89586-idha54` (session `42101`). It is queued in the initial command admission before source capture. The native test compile and managed tooling setup requests are still active.

The replacement captured `7cc6bae1a0647498695ce5787a6bf592138de4565b56556bcb20c42deb9a8838` in `/Users/ueli/.l/3f08/s/repo-5`. It includes 211,738 files. All 109 distinct references across 28 variant declarations and 16 sites exist in this capture. The XLSX entry and both graph publication files match their live bytes.

The release is now queued for its first graph slice under the new sealed host. The separate automatic dependency sync owns a live reservation and was progressing through fleet packaging (703 of 1,035 units at the last sampled report). The guarded process scan found no fallen-owner trees. The capacity issue remains recorded under `g1-m15-656`. Neither the release nor focused native compile has produced an output yet.

The remote deletion-test request reached placement on g1-m16 after its disk availability improved. It returned exit 2 because the worker had 857 MB of the required 1,536 MB (`20261228T074133874Z-31588-4mt2a6`). The 07:59 free-host check found g1-m22, which still refused the native preflight for missing Cargo grant peaks, and g1-m12, whose readiness loop is stale. No remote test result was obtained.
