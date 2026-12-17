# Launcher confirmation in short viewports

When a command changes the repository, the launcher selects the first line of the confirmation screen. Previously the click handler accepted only the separate Start row, which lay below the visible area on short terminal windows. Enter could confirm the same request while pointer users could see only the warning.

The confirmation screen now puts the localized Start control and warning together on its selected first row. Enter and a click on that row submit the same request. The configuration still opens an explicit confirmation, and other rows remain informational.

The new Rust launcher law reproduced the original bug against a one-row viewport. Its language-neutral fixture covers English and German at one row and wider viewports up to twelve rows. It compares keyboard and pointer outcomes for the same ticket command. [SQLite](dashboard-confirmation-oracle.py) reproduced all four expected command selections. The scoped whitespace and source-limit checks passed.

The full launcher suite passed all twelve Rust tests. Two initial failures were stale catalogue expectations: the registry already offers Ticket Open, so the shared fixture now lists that existing command and the corresponding total of 27. The terminal pointer law also checks that a click on adjacent information leaves the task unstarted and that selecting the first row starts exactly one task.
