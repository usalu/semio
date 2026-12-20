# Dashboard Fleet Timeout Publication

When a Fleet store read exceeded its deadline, each matching due watch copied and encoded its own saved or partial fallback. The Fleet pump now constructs one publication per overdue active source for watches whose requests exactly match the pending read. It reuses that publication only for the current pump turn. The number of retained publications is bounded by the existing concurrent-store-read limit. Each watch still owns its send position and refresh deadline. Other request scopes and cancelled reads retain their existing handling.

The neutral fixture includes two matching due watches, a due watch with a different range, and a matching watch before its deadline. SQLite derived those four outcomes in run `20261220T033106003Z-37074-nc0vyt`. The mounted native test checks the delivered store state for each watch and verifies that the two matching views have the same encoded allocation. Its fixture mount and scoped whitespace checks passed in runs `20261220T033105844Z-37075-0yx0h1` and `20261220T033105840Z-37073-pblez9`.

The selector `semio-framework-repo-dashboard-daemon::fleet::tests::one_overdue_saved_snapshot_serves_matching_due_watches` remains unrun. No additional compiler, installer, or Dashboard was started.
