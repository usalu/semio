# 🔁️ Outgoing changes stopped: what a restart would do (23 Dec 20:11, read-only)

## Recommendation

Restart after preparations: refresh the backup, save the list of paths changed on both sides (below), let the running compile-health check finish, and restart while `repo replica status` shows 0 events behind and a newest snapshot older than a few minutes.

## Not established

- Nothing was run. Behaviour is read from the tree source; the installed binary is from 21 Dec and may differ.
- New files were taken from `git ls-files` ignore rules, not the replica's own, so their count is an upper bound.
- Why the first proof ended with `basis: none` was not observed. How the draw scene manifest was replaced is still unknown.

## 1. What goes out

- Deletes that become events: **0**. Register rows without a file: 108040, all below `.cache/` ({'.cache': 108040}). `.cache/f` never leaves the machine (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🛂️policy/🦀️.rs:135`), so the publish pass only drops the rows.
- No moved, missing or `🗑️generated` shared file was found among the register rows (1310291).
- Puts: 324 changed files and up to 803 new ones. By top folder: {'✏️s': 607, '🧰️framework': 305, '.🧬semio': 203, '🌎️hub': 5, '.claude': 1, 'Cargo.lock': 1, 'Cargo.toml': 1, '📋️build-owners.json': 1}.
- Breaker: not involved. The installed binary has no `publish_window` (its schema key is absent from the file).

First 20 register rows without a file (none is sent):

- `.cache/f/index-base`
- `.cache/f/index/.agents/skills/clean/SKILL.md`
- `.cache/f/index/.agents/skills/commit/SKILL.md`
- `.cache/f/index/.agents/skills/micro-commit/SKILL.md`
- `.cache/f/index/.attempts`
- `.cache/f/index/.cargo/config.toml`
- `.cache/f/index/.claude/launch.json`
- `.cache/f/index/.claude/settings.json`
- `.cache/f/index/.codex/config.toml`
- `.cache/f/index/.devcontainer/Dockerfile`
- `.cache/f/index/.devcontainer/devcontainer.json`
- `.cache/f/index/.exit`
- `.cache/f/index/.github/actions/native-repo/action.yml`
- `.cache/f/index/.github/dependabot.yml`
- `.cache/f/index/.github/workflows/build-system.yml`
- `.cache/f/index/.gitignore`
- `.cache/f/index/.metadata_never_index`
- `.cache/f/index/.storybook/main.ts`
- `.cache/f/index/.storybook/🧪️tests/🧪️browser-discovery/🟦️.ts`
- `.cache/f/index/.storybook/🧪️tests/🧪️browser-runner/📚️suites/🟦️.ts`

## 2. Both sides changed since 03:35: 200 paths

- 191 are rows the replica kept over an applied peer head (not verified). The publish pass judges them: merge, else either the head stays (**our file is replaced**, our bytes under `.cache/f/lost`) or ours goes on top (theirs under `lost/`); three or more files back to known older content are held as a burst (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs`, `kept_clash_verdict` and `keep_then_replace`).
- 7 rows are verified: ours is published as the successor of the peer's content, with no copy under `lost/` (theirs stays in the journal and blob store).
- 2 have a peer head that is not applied here; the stale rules decide (merge, hold or keep under `lost/`).
- 177 of the paths are `Cargo.lock` files, mostly against g1-m21's puts.

| path | peer | peer put |
|---|---|---|
| `.claude/launch.json` | g1-m11 | 23 18:53 |
| `Cargo.lock` | g1-m18 | 23 18:50 |
| `Cargo.toml` | g1-m17 | 23 17:47 |
| `✏️s/Cargo.lock` | g1-m21 | 23 17:12 |
| `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` | g1-m20 | 23 18:48 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock` | g1-m22 | 23 19:37 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock` | g1-m02 | 23 18:04 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock` | g1-m02 | 23 18:04 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock` | g1-m22 | 23 19:38 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/Cargo.lock` | g1-m21 | 23 16:53 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock` | g1-m14 | 23 19:47 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` | g1-m21 | 23 17:12 |
| `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock` | g1-m21 | 23 17:12 |
| `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏗️fem/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock` | g1-m14 | 23 19:46 |
| `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock` | g1-m11 | 23 19:51 |
| `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📋️forms/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📕️norm/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` | g1-m21 | 23 16:54 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📝️text/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📦️packages/🦀️rust/Cargo.toml` | g1-server | 23 19:57 |
| `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock` | g1-m18 | 23 17:01 |
| `✏️s/🔌️plugins/🗄️stdio/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.lock` | g1-m14 | 23 20:07 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🧩️puzzle/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🪐️space/🫀️catalog-documents/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock` | g1-m21 | 23 16:55 |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🧑‍💻dev/💡️services/Cargo.lock` | g1-m21 | 23 17:13 |
| `✏️s/🧑‍💻dev/📐️cad/Cargo.lock` | g1-m21 | 23 16:56 |
| `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock` | g1-m21 | 23 16:56 |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock` | g1-m21 | 23 17:13 |
| `🌎️hub/Cargo.lock` | g1-m21 | 23 19:48 |
| `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock` | g1-m21 | 23 16:56 |
| `📋️build-owners.json` | g1-m21 | 23 17:34 |
| `🔒️dependencies.json` | g1-m18 | 23 12:46 |
| `🧰️framework/Cargo.lock` | g1-server | 23 18:16 |
| `🧰️framework/Cargo.toml` | g1-server | 23 19:09 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` | g1-m02 | 23 15:47 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/↔️width/🔣️.json` | g1-m01 | 23 15:29 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/↔️width/🟦️.ts` | g1-m01 | 23 15:29 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-class/🐍️.py` | g1-m02 | 23 15:52 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-class/🔣️.json` | g1-m02 | 23 15:52 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-class/🟦️.ts` | g1-m02 | 23 15:52 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` | g1-m21 | 23 16:28 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🪪️execution-lease/🟦️.ts` | g1-m14 | 23 06:33 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🪪️execution-lease/🧪️tests/commit-witness-capability.json` | g1-m21 | 23 14:12 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts` | g1-m02 | 23 15:27 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🗃️instance-registry/🦀️.rs` | g1-m18 | 23 12:14 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs` | g1-m21 | 23 14:00 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🦀️.rs` | g1-m21 | 23 07:25 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🔨️modules/📡️replication.json` | g1-m22 | 23 16:16 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/📏️lines/🦀️.rs` | g1-m02 | 23 15:54 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs` | g1-m02 | 23 15:54 |

## 3. Restart

- Command (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/README.md:216`): `kill <pid in .cache/f/daemon.lock>` (now 13048); the service manager (`boot.sh` → `boot.mjs`) starts it again.
- Stops with the daemon (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🛟️supervise/🦀️.rs:393`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚀️slots/🦀️.rs:341`): compile-health (with its running `cargo check`), fleet-mesh, fleet-host, fleet-power.
- Keeps running (`outlives` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🔣️.json`): build-agent, build-scheduler, build-cache, so fleet jobs continue. Builds you started yourself are not children of the daemon.
- Success: `Published N change(s)` in `~/Library/Logs/semio-fleet-replica.log`, and `repo replica status` reports more than 0 publishes.
- Failure: no such line after some 15 minutes and the saved state (a copy of `.cache/f/state.ckp`) still holds `"basis":"none"` in its `manifest-proof` memo. The proof gives up when the snapshot is ahead of the loaded cursors or cannot be read (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧾️proof/🦀️.rs:115-124`).
