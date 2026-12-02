# Graph owner-facts scratch storage

The Windows temporary drive reached 2.06 GiB free during concurrent native builds. The Print and Studio retries were stopped through their own execution sessions. Eight regular `semio-owner-facts-<pid>-<uuid>.pages` files in the OS temporary directory had been last written on November 28 or 29, and every PID encoded in their names was absent. The graph code confirms that the files hold per-process cache pages and are removed by ordinary close or exit.

The eight resolved files were direct children of the OS temporary directory. They were removed as individual files and accounted for 1,631,306,112 bytes. The removal left 3,732,930,560 bytes free on C:. The drive later recovered above 5.7 GiB after the lower-priority build sessions released their resources.

The former default put page files directly in the OS temporary directory. Windows interruption can bypass the close hook and leave files outside Repo's scratch sweep. The store now uses the shared owner-PID scratch helper by default. That places abandoned directories within the existing repository collector's scope. Its focused Windows suite passed eight tests and 68 assertions, including preservation of caller-supplied directories and unrelated scratch. See [owner-facts scratch verification](owner-facts-scratch.md).
