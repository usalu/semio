# Never-resolved rows in the hub's conflict log (23 December)

The 168 rows (131 `set`, 37 `stale-base`, none held) name **33 paths**.

| Paths | Reason | What is true now | Verdict |
|---|---|---|---|
| 22 | stale-base | live is a later fleet version, the replaced local version is in the history | leftover |
| 4 | stale-base | live is the incoming version, the replaced local version is in the history | leftover |
| 4 | set | live is a later fleet version, local version in the history | leftover |
| 1 | set | live is a later fleet version, no local version recorded | leftover |
| 2 | set | live is a later fleet version; the recorded local version is in no journal, blob or `lost/` copy | cannot be decided: nothing to compare |

The last two: `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts` (local `0cfff20d…`, incoming `a4586cc2…` of g1-m05) and `…/📜️script.ts` (local `6fe426fb…`, incoming `d7555423…` of g1-m05), both of the same set. There is no list of real conflicts with two versions: no row has a local version that still exists and differs from the history.

**Defined end** (engine part, next binary): a row that holds nothing (`set`, `stale-base`) is closed by the replica as soon as the path reaches a version of the fleet head again; a row whose local version exists nowhere is closed with that stated. Nothing closes them today, and the guard never touches these 33 paths.

**g1-m21, g1-m18:** not obtainable: `.cache` is refused by `repo fleet mesh call … read` and `status` carries no count. The guard's window row now logs `openPaths`, so the number is in its log after the stage lands.
