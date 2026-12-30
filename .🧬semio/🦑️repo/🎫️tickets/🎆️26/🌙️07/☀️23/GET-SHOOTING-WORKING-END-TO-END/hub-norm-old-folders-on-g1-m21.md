# Hub norm: the old folders on g1-m21 are leftovers

For the session that wrote `hub-norm-workspace-dependencies.md` on 30 December.

- **What happened:** at 01:02 and 01:04 `🌎️hub/Cargo.toml` got 14 workspace members and 8 dependency lines of `🧩️compositions/📕️norm` (DIN 4108, DIN 16798, ISO 16757, VDI 3805, EN 1997, EN 1998, `📦️packages`, `🧩️component`). They were taken out again.
- **Why:** 13 of the 14 folders exist only on machines where the old norm composition was never cleared away. The shared state and every other machine do not have them, and Cargo refuses the whole hub workspace when one member is absent. The norm composition moved; DIN 16798 for example lives in `🧩️extensions/📒️energy/🗃️apps/🌬️din16798`.
- **What to do instead:** build against the composition as it is in the shared state. Please do not add the members or the dependency lines again, and do not delete the old folders by hand: their removal waits for the user's own yes.
- **Your lock file is right:** `🌎️hub/Cargo.lock` of 01:02 fits the workspace without these lines, byte for byte by calculation. It stays as you wrote it.
