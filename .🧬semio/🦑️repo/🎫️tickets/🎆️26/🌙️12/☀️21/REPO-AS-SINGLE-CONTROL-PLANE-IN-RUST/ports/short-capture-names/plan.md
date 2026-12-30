# Short capture and lane names (macOS, Linux)

Goal: no captured or lane file above 256 characters with a 20-character user name.
Short root: macOS 35, Linux 34. Longest captured file: 210. `<root>/c|s/<name>/<file>` leaves 7 characters for `<name>`.

| Folder | Today | New | Ownership is proven by | Missing or unreadable proof | Two owners, one name |
| --- | --- | --- | --- | --- | --- |
| Capture `c/<id>` | 12 hex | 7 hex of the digest | the receipt inside (full digest) | the folder is kept, the capture refuses | refuses: the receipt names another digest |
| Stage `c/.t…` | `.t<pid>-<8 hex>[-n<ns>]` | `.t<5 hex>` | `<stage>.owner` beside it (pid, PID namespace), written before the folder | the folder is kept | the record is created exclusively; another nonce is drawn |
| Lane `s/<lane>` | any length | names up to 7 lower-case characters stay, else `~` + 6 hex | `<lane>.name` beside a hashed lane (full name); a verbatim lane proves itself | a hashed lane is neither used nor pruned | refuses the folder, the next lane of the pool is tried |
| Backup `s/<lane>.frozen` | unchanged | unchanged | the lane | unchanged | unchanged |

The backup keeps its suffix: it holds lock files only (`ownWrites.names`, longest path 119).

## Relation to `T/ports/cache-gc/` (ab80)

Their stage patches own the `repo land` stage overlays (sessions, writer locks); they do not touch checkout snapshot
stages or snapshot lanes. No file of theirs is changed here. The rule is the same as theirs: what cannot be read
protects. Their stage wiring is in the tree. This patch is stacked on `ports/windows-short-root/` (both edit the
checkout snapshot schema), so it goes in after it and does not apply without it.

## Once, after applying

Captures with 12-character names and stages named `.t<pid>-…` have no record the new code reads, so no prune removes
them. They are removed by hand once (`<short root>/c/*`, with no build running). Lanes with long names are still
listed, pruned by age as before and no longer taken.
