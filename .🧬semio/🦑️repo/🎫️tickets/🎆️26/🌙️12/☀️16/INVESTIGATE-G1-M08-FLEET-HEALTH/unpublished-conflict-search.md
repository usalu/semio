# Unpublished Hashes in Conflict Notices

At 06:03 UTC, the read-only replica conflict listing returned 14,298 notices, including 659 for g1-m08. None of the then-missing unpublished hashes matched a listed loser digest. This checks only the returned conflict-notice index at that point in time; it does not search unlisted blobs, later notices, inaccessible peers, or other storage, and it does not establish that the missing bytes are irretrievable.

At 06:07 UTC a fresh listing of 14,300 notices contained no winner or base digest matching the then-missing unpublished hashes. The same point-in-time and coverage limitations apply.
