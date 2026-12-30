# Entered group resolution

The selection scope identifies the smallest group that contains all selected frames and still has an unselected member. Whole-group and nested-group navigation use this result to determine what the next click selects. The new implementation indexes membership, visits each page frame once and propagates membership counts from children to parents. Authored group order still breaks ties.

The shared fixture covers entering, completing and leaving groups, nested selections, duplicates, unknown IDs and frames outside groups. An independent SQLite recursive query and the actual Rust function agree across 15 cases. On the 192-frame stress fixture the deepest single-frame selection went from 36,864 frame reads (`20261228T105349815Z-97904-i51is4`) to 192 (`20261228T105421147Z-98828-wgqjcm`).

The mounted Rust command test is pending. This change is newer than the sealed proof cut.
