# Saved follower status in update guard

An idle browser follower with no pending edits is classified as saved, but the unload guard forwarded its write-failure marker to the shared shell view. This could mislabel a different active writer, hide its real failure, or reject an update while that writer was still saving. The guard now forwards only failures belonging to an unsaved attachment.

The language-neutral cases exercise a saved, pending, and failed writer alongside an idle follower. The mounted React hook checks the published shell snapshot and actual update wait event against an independent SQLite oracle. The initial focused run failed all three cases before the fix (run 20261230T042423461Z-43966-ts92v0) and passed all three afterward (run 20261230T042446016Z-56184-csuwm8). This does not claim live two-tab browser coverage.

A subsequent extended run did not complete and was cancelled; the extra case was removed. The current three cases were rerun successfully (run 20261230T042742566Z-51135-rbj1im, 3/3).
