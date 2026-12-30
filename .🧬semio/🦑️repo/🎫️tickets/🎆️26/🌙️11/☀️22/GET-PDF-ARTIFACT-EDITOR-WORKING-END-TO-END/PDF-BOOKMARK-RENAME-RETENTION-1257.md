# Bookmark unchanged-title and indentation regression

27 December 2026, 12:57 UTC.

The current shared tree had both the new-parent indentation guard and an unconditional expansion after the child was added. The strengthened source check reproduced the regression. Removing the unconditional write restores the prior closed/open state of existing parents and still opens a parent when it gains its first child. The three independent reader controls confirm signed outline counts and child order.

A rename resolves the actual bookmark path and validates unchanged input before copying the outline tree. An exact unchanged nonempty title now returns an empty mutation batch. Missing bookmarks and invalid empty titles still fault. Whitespace in a changed nonempty title remains part of that title. The source regression failed before the change, and the mounted native test covers all four outcomes. No current-source browser or native execution has run.
