# Build from a private manifest on a machine that is behind (design, not built)

Source: reading by the agent that wrote the membership stages, 27 December, about 21:50. Nothing was measured.

**Today, with `membership-absent-stays-stage`:** a listed package that has not arrived stays in the list, and the preparation ends with one line that names it.

**Why a private manifest is large**
- Cargo finds the workspace manifest by walking up from the members; the agent knows of no option to point it elsewhere. So a private manifest needs a private tree.
- `prepareCargoWorkspaceInvocation` returns nothing; about ten callers then run Cargo with their own arguments on the shared tree. All of them would have to change.
- The tree has about 400,000 files (`manifestRows` in `attest.json`). How long a lane takes was not measured.

**Steps it would take**
1. Check that the requested packages and all their dependencies are there; if not, end with today's line.
2. Make a lane (private copy of the sources).
3. Only there: the workspace manifests without the missing members, and a private lock.
4. The preparation returns arguments, folder and environment; every caller uses them.
5. One line in both languages with the packages left out.

**Correctness**
- A private lock can resolve other versions and so give other units.
- Build scripts can read the root manifest and the lock, so nothing from such a build may go to the fleet's cache.
- An own target folder means a cold build; a shared one risks mixing two trees.

**Decision (remote-cache-exec):** not now. The end with one line is correct and safe; the effort belongs to the reason why machines fall behind.
