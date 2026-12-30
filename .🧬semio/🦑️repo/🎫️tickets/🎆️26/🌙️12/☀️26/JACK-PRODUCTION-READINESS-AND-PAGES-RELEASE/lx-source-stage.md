# lx preview source candidate

`🗑️generated/lx` preserves the 22 jn candidate writes other than the two stale root locks: 18 existing bases matched live, and four new paths were absent at selection. Every copied file was SHA-256 checked against jn; the isolated LSP lock remains `0afabe7ef1bb2997e2a6f37ca2b8deba016d8f2069d95425dd90a835d4384d27`. No deletions are staged. Maximum absolute staged tree path length is 246 UTF-16 code units. The input jn stage was not changed.

Both root lock writes and their stale bases were removed from the candidate. Their live SHA-256 values were independently sampled before and after staging: framework `033c3985464a60bd9cc8e2616f8f492ad0e7e15e617ce7b8e21d400f571ff1ee`, Jack `7164da7b16a1c3c700ef2a67a181544a739aab50ed2a801c5f77bbb24a8edb23`. The overlay will therefore see the live locks, subject to normal concurrent source custody. The preparation used `prepare-lx.ts` through Repo.

This is a source candidate, not a landable or lock-verified changeset. Run the canonical stage lock owner against it, validate all resulting locked workspaces, and recheck all live bases, absent additions and the two sampled lock hashes before relying on its outcome. No lock regeneration, build, or landing was started here.
