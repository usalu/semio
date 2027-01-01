# A guard that tells within minutes when an arriving manifest closes a workspace (1 January 2027, 07:35; page first, program in the afternoon)

Asked by the coordinating session through fast-landings. Watching side: this session. Landing side: fast-landings.

## The case it is made for

1 January: 06:13:37 g1-m01 sends nest 3d's manifest with a new dependency, without 🌎️hub/Cargo.lock. 06:30 found by chance. 06:31 entry for the author. 06:50:39 a second manifest, nest 2d. 06:57:52 the bell rings for the second line. 06:57:55 the author sends the lock with both. Closed for 44 minutes, 17 of them unnoticed. The lock watcher had the first line in its state at 06:32:33 at the latest.

## The second case, the same morning

07:52:01 g1-m18 sends the hub's old list, which names four crates live does not have. 07:56:23 g1-m10 sends drawing's manifest without the manifests of two new crates it names. closed-bell.py rang at 08:03:18, and only for the second: it compares locks with manifests, not names with folders. The first was found by change-sets' guard, which watches that one list. Hence law 8.

## What is there

- **The lock watcher** (🔒️lock-watch, runs on the hub): knows all 299 workspaces, which manifest asks for which line, and has Cargo write the lock that fits. It tells nobody.
- **closed-bell.py:** reads its state every 20 seconds and rings in this session for the hub, the root and the framework.
- **locks-of-a-manifest.py** (fast-landings): says before a landing which locks a changed manifest makes stale.

## What is missing, in three steps

| | Step | Who |
|---|---|---|
| 1 | **Tell everybody, not this session:** for each workspace that was whole and is shut now, one entry for the sender with workspace, manifest, missing line and minute; in both languages; one entry per workspace and manifest, not one per round; closed by itself when the lock fits again | watching side |
| 2 | **Lay the mend:** a stage with exactly Cargo's lock when only own packages are concerned. Outside packages are only named, never laid | watching side |
| 3 | **Land it or not:** papers, the look at the running Macs (locks-on-the-running.py), GO. Never by itself: the author's own sending comes first, as it did today | landing side |

**How fast:** the watcher reads only what has changed since its last round. A quiet round takes about one to two minutes, but one in which 248 workspaces had to be read anew and 181 asked of Cargo took 49 minutes tonight. For the guard the few workspaces many depend on come first: 🌎️hub, the root, 🧰️framework, ✏️s; then those somebody has opened today; then the rest.

**Who is told when nobody can be told:** six to nine Macs have their sync off and may not see entries. Then the coordinating session gets the line.

## What it must not do

- Ring for a workspace that was shut before, or for the 14 that are known to wait.
- Ring twice for one cause, or for the minutes between a manifest and its lock in the same set. So it waits two rounds or 90 seconds, whichever is later.
- Write into anybody's manifest or lock on live. It lays stages only.
- Call a lock whole because Cargo did not answer. "Not known" is its own word.

## Laws to write first

1. Today's case from its real times: one entry after the first manifest, a second for nest 2d, both closed when the lock comes.
2. Manifest and lock in one set: silence.
3. A dependency from outside: named, no stage.
4. A workspace shut before the start: silence.
5. The watcher's state is older than ten minutes: "not known", not "whole".
6. The author sends the lock while the stage is being laid: the stage falls away.
7. A Mac that only receives holds an own one of this lock (g1-m17 this morning): the stage waits and its author is told, or it is named to the landing side. An answer that does not come is "not known" and waits as well. (Wish of fast-landings, 07:30.)
8. A member list or a path dependency names a folder without a manifest on live: rings at once, without asking Cargo. Paths of the root's own list are taken from the checkout root.

Test without a compiler, as for the lock watcher: a small tree of manifests and locks; cargo metadata --locked itself as the second opinion.

## Later, the better place

The change set holds such a sending back on the author's own Mac, or takes the lock along. Then this guard is only the net below it. The case is with fast-landings for the trial of the switch.
