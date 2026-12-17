# Graph partial memo orphan custody

The selected graph's `writeAdmissionMemoV1` writes `<stable-name>.<UUID>` with exclusive create and renames it to the stable name when complete. The selected partial memo reader and compactor match only `<64hex>.partial.<six digits>.json`; UUID-suffixed staging names are never reader-stable memo names. The writer holds `buildGraphScopeWriterResourceV1(graphRoot,scope)` exclusively over its load. The graph closure policy's orphan age is 3,600 seconds.

The ticket script `📜️inspect-orphan-graph-memo.ts` was initially prepared for exactly one observed candidate, `f6cc383ae5885f0a2577e361a7ca95f68331b4b72555ea021e7f7a7b3fe19472.partial.000006.json.c563b94f-ee72-4de8-901f-20dd46683881`, and does not enumerate or touch other files. It now also allows one explicit second candidate by a separate argument; neither stable `.json` files nor the current scope are selectable. It takes the existing graph native-image shared lease and the nonblocking exclusive scope writer bucket `build-graph-state:/Users/ueli/Documents/semio/.cache/b/g/m:scope:3276`. Under those leases it verifies the unique `hdiutil` mount-to-backing mapping and first-party cache-store root/backing identities, graph mount and parent, file device/inode/size/nanosecond stamps, regular single-link status, age, and absence of another open holder. It rechecks descriptor, name and image identity before its optional unlink. `check` performs no unlink; `retire` was not run by this agent.

Managed light check `20261216T090226534Z-4997-bf9c1i` passed: candidate size 263,149,502 bytes, 263,151,616 allocated bytes, age 182,779 seconds; root identity `16777243:2`, backing identity `16777227:33686800:8588926976`, image free 681,193,472 bytes. The current 5495 scope was excluded by the hardcoded exact name. A subsequent check `20261216T090248651Z-5428-tyv6ef`, after adding an additional last-moment file/open-holder check, refused with ENOENT because the exact candidate had disappeared. No inference is made here about which owner removed it. A new candidate requires a fresh bounded proof; the script fails closed on the missing named file.

The coordinator confirmed first-candidate retirement run `20261216T090244013Z-5353-y3cla7`: graph image free rose from 681,193,472 to 944,316,416 bytes. A second explicit candidate `8a7e3a5281a32b86b17b2c496f54818ce7b78224e15365163609444970b9ad6d.partial.000000.json.2bdb7409-dc1a-443c-b31b-4e53bd604670` was checked without deletion in managed light run `20261216T090331563Z-6219-tmjyqe`. It acquired scope bucket 813; the same image identity, exact inode and stamps, no other open holder and 186,588-second age passed; size was 214,207,828 logical and 214,208,512 allocated bytes. The coordinator owns any subsequent explicit retirement.

The coordinator confirmed second-candidate retirement run `20261216T090346306Z-6548-xfin5y`; total reclaimed by the two retirements was 477,360,128 allocated bytes, and graph image free was 1,158,553,600 bytes. A new exact inventory contained six remaining old UUID-suffixed partial staging files: five with allocated blocks and one empty. The only other matching temporary belonged to the active 5495 scope and was excluded. The script now requires an explicit candidate ID, rejects unknown IDs, and requires at least 86,400 seconds of age as well as the owner's 3,600-second threshold. It never accepts a stable `.json` name or 5495.

Each candidate passed its own managed light `check`, preserving the same backing identity, nonblocking image and scope leases, no other open holder and exact named file stamps. No candidate below was retired by this agent:

| ID | Scope prefix | Allocated bytes | Writer bucket | Check run (2026-12-16 UTC) |
| --- | --- | ---: | ---: | --- |
| third | 8a7e | 148,275,200 | 813 | `090441343Z-7735-jhrgha` |
| fourth | 6a62 | 98,455,552 | 1889 | `090442445Z-7750-ef7hed` |
| fifth | 4d2b | 94,998,528 | 1578 | `090443597Z-7792-29bplw` |
| sixth | 8a7e | 84,074,496 | 813 | `090444763Z-7850-h14v1x` |
| seventh | 8a7e | 53,047,296 | 813 | `090445198Z-7864-sum157` |
| eighth | 8a7e | 0 | 813 | `090445627Z-7889-01rm1w` |

Total measured allocation is 478,851,072 bytes. Every `retire` operation, if separately authorized, reruns the physical, lock, open-holder and age checks; a previous successful check is not reused as a deletion authority.

The coordinator retired the five nonempty remaining candidates, with exit 0 for each. Managed run IDs were `20261216T090512841Z-8355-mlyvsc`, `20261216T090513604Z-8383-6zs9b8`, `20261216T090513952Z-8399-y5wjqx`, `20261216T090514347Z-8430-ahtly4`, and `20261216T090516590Z-8476-c8z0g4`. Across both batches, 956,211,200 allocated bytes were removed. The graph image reported 1,599,012 KiB free afterward. The empty candidate was retained. The stable segments and current 5495 staging file were checked after the batch.
