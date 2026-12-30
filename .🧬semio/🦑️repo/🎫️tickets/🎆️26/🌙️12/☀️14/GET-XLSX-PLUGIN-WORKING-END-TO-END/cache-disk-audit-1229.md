# Bounded disk-recovery audit

At 14:23 UTC the repo capacity status reported 13,882,179,584 free bytes and hard disk pressure. The shallow cache ledger records native:b/tmp at 1,896,763,392 bytes from an earlier recorded sample, not a live recursive measurement. Only its immediate entries and their immediate children were inspected. No file was deleted and no GC was requested.

The xlsx-pane-wasm scratch folder contains seven regular uid-501, single-link files. Values below are logical bytes and st_blocks × 512 allocated bytes, not a guarantee of APFS physical space recovery:

| File | Logical | Allocated | Direct shallow ticket reference |
| --- | ---: | ---: | --- |
| rebased-5.wasm | 368,987,161 | 368,988,160 | none found |
| rebased-4.wasm | 368,977,715 | 368,979,968 | none found |
| rebased-4-slim.wasm | 185,717,394 | 185,720,832 | none found |
| rebased-5-slim.wasm | 185,731,256 | 185,733,120 | none found |
| release-8-slim.wasm | 185,374,740 | 185,376,768 | none found; release provenance unresolved |
| merged-7-slim.wasm | 174,866,744 | 174,870,528 | pane-run6.env.sh:8 |
| semio-native-transpile | 36,344,392 | 36,347,904 | pane-run6.env.sh:9 and pane-run5.env.sh:5 |

The four rebased files total 1,109,413,526 logical and 1,109,422,080 allocated bytes, dated Dec 24–25. The release-named file has no direct shallow reference but its supersession is not established. The merged-7 component and transpiler are inputs named by retained pane scripts and should be preserved. Several other pane scripts refer to older scratch paths, some no longer present. The tracked repo git grep for xlsx-pane-wasm returned no matches; shallow searches in the three XLSX ticket roots found the noted shell-script references. This does not search arbitrary untracked files or establish future use.

A file-specific lsof query for all seven files returned exit 1 with no output or stderr, meaning no handles were observed at that instant. Bounded ps checks of live lease-holder PIDs 442, 56092 and 87312 showed no scratch-path or pane-run6 reference; they do not prove that other children or later invocations cannot use the files. The dependency-sync holder and other shared native-fixed-image holders remained live.

The sanctioned cache collector has no exact file selector: its closed CLI supports area and reclaim budgets, while resource selects bytes or inodes. More importantly, cache-gc/🏃️runner/🟦️.ts:524–533 only removes old empty unknown folders and otherwise records/reports nonempty undeclared entries. Consequently cache gc --area=undeclared cannot reclaim the nonempty scratch folder even after lease release; the prior dry-run also waited on a shared native image. An exact lease-aware collector or an explicitly authorized owner-reviewed recovery is needed. No currently supported exact reclaim operation was established by this audit.

## Follow-up after four-file recovery

At 14:32 UTC repo capacity reported 16,161,456,128 free bytes and hard pressure, about 3.17 GB short of 18 GiB. The native:b/tmp ledger number was still the earlier 1,896,763,392-byte recorded sample. The four rebased scratch files were no longer present; the remaining pane folder held the preserved merged-7 component, transpiler and release-8-slim component. This review did not delete anything.

A shallow inventory of the three XLSX ticket generated roots and one immediate child level found no additional 3 GB direct-file candidate. The old UI-alignment ticket generated/catalog contains 22 Dec 9 log files with 228,032,512 allocated bytes; its generated/pdf and generated/docx log files total another 21,377,024 bytes. These include shared stdio evidence and would not meet the target. The formula ticket largest direct generated file was 5,554,176 allocated bytes. Nested probe and UV-cache directories were not recursively measured.

Historical ~/.l/3f08/xlsx-site, xlsx-site-2, xlsx-rebased, xlsx-fallback and xlsx-next contain framework/source trees and Cargo manifests; xlsx-work contains keep, restore, patches and source recovery material. They are not established disposable data. Shallow xlsx-work/logs inspection saw 221,319,168 allocated bytes among the first 200 of 238 entries, including source-sync and build evidence. Old xlsx-work/site/dist and site-2/dist each include a generated XLSX core WASM (182,452,224 and 182,898,688 allocated bytes respectively) plus receipts; they are old site build artifacts but their retention and extent sharing are unproven, so they are not identified as eligible removal. No recursive size scan, other user-data removal or duplicate collector was attempted.

The undeclared-area collector source still preserves nonempty unknown folders, and the ledger listed no retired roots. At the later lease readback native-fixed-image .cache/b/l had live shared holders 442, 7102, 11346, 11567 and 11574; the prior dependency-sync PID 56092 was absent from that readback. A sanctioned exact reclaim path for another approximately 3 GB was not established within this bounded scope.
