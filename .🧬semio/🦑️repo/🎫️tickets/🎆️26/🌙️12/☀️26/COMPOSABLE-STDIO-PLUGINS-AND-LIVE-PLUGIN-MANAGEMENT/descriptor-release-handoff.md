# Exact descriptor release handoff

The ordered release follower now reads the component launcher's complete declared command and checks it against the authored stdio roster, prototype profile and retained-source flag. It matches the declared command to its repository run receipt before following it. It tolerates a receipt that has not been written yet and skips unrelated run announcements. The downstream validators still require successful exit and verify the published artefacts independently.

The new proof first failed in `20261227T143318437Z-5524-zw8dmr`. Nine release-binding cases passed against SQLite in `20261227T143405542Z-11200-ukk6gt`, and the five existing queue and terminal cases passed in `20261227T143541184Z-23130-4kqqma`. In `20261227T143432213Z-14783-7n1jt9`, the current launcher evaluated to waiting. Its observed declaration also matched the historical receipt's 200-character command summary, while that receipt's terminal status remained failed.

Only the old pre-admission follower was stopped. Its run ended with exit 130 and the two exact publisher processes remained live in `20261227T143456093Z-17636-a5ff3z`. The updated follower is live as `20261227T143501195Z-18030-c8w7sh`, with no downstream release started. The publisher remains before host admission.

The first memory-bound request belongs to a separate live Lowpoly release playground. The capacity ledger reports no proven stale lease or cycle. The native operator routes to the existing workspace target, and the staged release path verifies descriptors rather than publishing them. See [process ownership](capacity-pid-ownership-20261227.md) and [alternate release routes](narrow-descriptor-release-routes.md).
