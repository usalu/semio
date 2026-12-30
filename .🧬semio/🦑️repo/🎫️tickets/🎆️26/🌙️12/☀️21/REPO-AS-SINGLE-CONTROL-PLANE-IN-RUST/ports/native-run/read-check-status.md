# Read check: which tasks may be checked

Produced by `read-stamp list` (from `read-stamp.patch`, run from a scratch copy on 2026-12-22). No task was run. Full output with one reason per task: `../../🗑️generated/read-stamp-list.txt`.

**Result: 0 of 5070 tasks qualify.**

| Not checked because | Tasks |
| --- | --- |
| cached | 3828 |
| not declared as a check (`metadata.semio.cache.class` is not `diagnostic`) | 859 |
| not one `repo ./📜️script.ts` command | 170 |
| the command names a writing word | 91 |
| keeps running | 63 |
| declares no inputs | 53 |
| an input cannot be resolved | 6 |

The rule was not loosened.

## Missing declarations to correct at the source

- `@semio-tech/cargo-workspaces:members-verify`: declares `^default`, which the fingerprint cannot resolve.
- Almost no task is declared as a check. Of the uncached script tasks with inputs, 523 declare `live`, 26 `side-effecting`, 13 nothing and only 6 `diagnostic`. A task that only reads needs `metadata.semio.cache.class: "diagnostic"`.
- Undeclared file reads per project are not known yet: they need oracle runs, and no task qualifies.

## How a check will be confined

The patch adds `confine` to the read oracle: on macOS the profile also forbids the network and every write outside `.cache` and the run's scratch folder. Linux and Windows report `not checked`.

## What the stamp binds

Declaration digest, digest of the oracle's sources, digest of all declared code files. The oracle reports only refused reads, so every declared code file counts as read: a superset, never fewer.
