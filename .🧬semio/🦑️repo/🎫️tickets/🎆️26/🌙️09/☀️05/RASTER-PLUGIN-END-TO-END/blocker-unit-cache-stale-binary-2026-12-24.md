# 🗑️ Blocker to file (when `repo` may run in the fleet checkout again)

**Summary:** Unit cache: the installed repo binary deletes freshly stored units, so every new lane recompiles (~25 min).

Severity blocking, category build, scope fleet, related `g1-m10-675`.

Binary generation `071845ab…` (`~/.local/share/semio/repo/g/`, Dec 22 11:21, sha256 `bd3a82e0cedef133f810951640053de0e35aad352a59cdcd19ee2782764ff05b`) predates packed CAS objects (`.z`, commit `efdf149e663`, Dec 23 14:40). Its `cache gc --area=cargo-unit-hashes` pruner counts a packed object as missing and removes the entry. Seen 2026-12-24 12:22: 239 entries removed although every object existed before and after; only raw-only entries survive. Earlier the same day: 616, 729, 255, 63, 788. The source (`…/🛤️native/🗑️unit-hashes/🧽️prune`, `forms()` reads `.z`) is correct. The self-reinstall failed at 08:23 (`~/.local/share/semio/repo/reinstall-last.json`, exit 2).

**Needed:** repair the reinstall and install a current binary at a moment that is safe for other sessions and replication.
**Workaround, untested:** start a new build with `SEMIO_REPO_BINARY` pointing at a current `repo` binary (the collector passes it on).
**Also:** a binary that does not understand the store format should refuse to prune.
**Not checked:** whether the old binary also deletes packed objects themselves.
