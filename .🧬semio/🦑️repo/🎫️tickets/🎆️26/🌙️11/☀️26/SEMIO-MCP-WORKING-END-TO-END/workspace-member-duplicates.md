# Workspace Member Duplicates

The managed native build refused the root Cargo workspace because its member list repeated two exact entries: the repository leases command and serve command. The first occurrence of each was retained, and only the later duplicate lines were removed; the relative order and set of unique members are unchanged.

Bun's TOML parser and an independent SQLite distinct-count query found zero duplicates after the repair: root 981 members, Hub 366 and framework 580. Before the repair, the root had 983 entries with two duplicate occurrences; Hub and framework already had none. No lock file or Cargo process was changed by this repair.
