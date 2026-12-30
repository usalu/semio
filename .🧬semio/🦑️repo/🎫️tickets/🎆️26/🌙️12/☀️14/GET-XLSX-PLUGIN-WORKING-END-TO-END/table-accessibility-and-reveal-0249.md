# React table range announcement and cell reveal

The worksheet row-range announcement now stands beside the ARIA grid while visually remaining in the same flex stack. The grid retains its element identity, scroll owner, row and column counts, and event routing. The existing Axe and Testing Library regression test confirms the grid has only the required structural children and the label remains available as a live status.

A fresh reveal operation for the same selected cell returns to the same scroll offsets. The test now independently exercises both a repeated notification for the already-seen operation, which leaves manual scrolling alone, and a fresh operation, which restores the previously measured offsets without moving focus or issuing a duplicate selection. The former greater-than assertion rejected an identical valid offset.

Run `20261228T024645154Z-27916-80k97l` reproduced both failures. The table and reveal suites passed all 38 tests after the repair in `20261228T024845133Z-31772-y823f2`. The current browser recovery tests also passed all eight scenarios in `20261228T024645145Z-27915-i51off`. At 02:49 UTC the preceding managed graph slice was still active and had reached 1,568 of 1,596 inferred projects in `20261228T024903233Z-32451-180npg`.
