# Worksheet Directory Readability and Work Audit

The isolated `🗑️generated/worksheet-directory-readable` candidates format the directory, index and presence source and rename only private helpers. `hashes.json` records exact input and output SHA-256 values. A canonical reformat from each exact input plus those private renames matched all three candidates. The prior source files and the active native test tree were not modified. The existing independent Python/SQLite/openpyxl fixture passed 270 cases, nine cancellation cuts and duplicate-scale checks; its provider, effects and worksheet are modeled. Its tiny native-wrapper test passed once. These results do not establish a production Cargo build.

The read-port check reported 20 files, 242,663 bytes and 2,938 active lines, but reported identical figures before and after the formatting changes. It therefore does not prove that the formatted Base closure satisfies source limits. Verify the actual composed Base sources and limits before mounting.

## Native path demand

The actual `PagedList` uses 4,096-byte pages and a 16-way page tree. Its original source lookup quotes `4 + tree_height + ceil(bit_length(page_number)/4)` work units. For `MAX_CELLS = 16,384` and the observed 64-bit target layouts:

| Owner | Elements per page | Last page | Height | Source Work | Enclosing Work | Lookup depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Directory `u32` | 1,024 | 15 | 1 | 6 | 8 | 2 |
| `Hit` (48 bytes) | 85 | 192 | 2 | 8 | 9 | 3 |
| `PackedRow` (12 bytes) | 341 | 48 | 2 | 8 | 9 | 3 |

Directory get/put adds one unit, and its index phase adds another. The hit and public row-lookup callers each add one to the source quote. Consequently late hit and row lookups cannot progress under a hard Work=8 cap, even though directory get/put can. The 48-byte `Hit` and 40-byte `WorksheetCellPosition` layouts were checked with the pinned compiler on this 64-bit host; other targets need their own layout check. These figures are path work, before any further enclosing driver charge.

`next_get_depth_demand` is `height + 1`; `push_reserved_source_demand` quotes `height + 3`; reserve quotes `max(current_height, selected_page_height) + 3`. Thus at these capacities the directory needs respectively depth 2 / 4 / 4, and hit and row pages need 3 / 5 / 5. For a populated leaf, `next_release_depth_demand` descends from 2 and adds one for the leaf, yielding `height + 3` (4 and 5 respectively); an empty or partially dismantled path may quote less. The current directory direct lookup supplies a fixed depth-one local demand while using a separately work-quoted source step; determine whether the outer effect contract must also reserve source traversal depth before treating this as sufficient.

The generic `reserve_one_work_demand` conservative bound is 108 on 64-bit and 68 on 32-bit (`HEIGHT_BOUND = ceil(usize::BITS/4)`). The current `reserve_one_funded` path does not consume that whole quote: `reserve_page_using_for_limit` checks nonzero work and charges one for a metadata or payload allocation while traversing its selected branches. The advertised bound and actual measured payment are therefore distinct; a Work=8 success does not by itself establish that branch traversal is metered. A persistent paid page selector, such as the staged stable bitmap selection, or a corrected shared reservation contract should resolve that separately.

## Required native checks

Use real `PagedList`, allocation effects and source receipts at full capacity. Test the final directory slot with Work=8; test late row and hit lookup with Work=8 (pending) then Work=9 (progress), checking unchanged cursor and authority on denial. Exercise page reservations at first allocation, root growth and deep paths with Work=8 while measuring branch work and capacity/copy/depth grants. Test each depth one below and at its reported demand. Cancel after a hit is appended but before its directory slot is written, then retire both owners under paid turns. Repeat target layout assertions on supported architectures. The existing native test uses smaller coverage and generous work, and cannot replace these cases.
