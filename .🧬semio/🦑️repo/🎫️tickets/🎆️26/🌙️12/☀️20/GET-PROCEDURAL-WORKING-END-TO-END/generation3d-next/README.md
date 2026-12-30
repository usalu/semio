# 🩹️ Repairs prepared as patches (not applied yet)

The live tree is frozen for a component build snapshot. **Write nothing under `/Users/ueli/Documents/semio` except files in this folder.**

Work: repair entries of `../generation3d-refusals.md` that break the rule “refuse only input without a sensible answer; otherwise give the result and say what was adjusted” (the table's last four columns give the adjusted result and how it is reported). Read CLAUDE.md first.

## How to make a patch

1. In your scratchpad folder `$S/next-<your name>/` keep two trees, `a/` and `b/`, mirroring repo paths. Before editing a file, copy it from the live tree into both.
2. Edit only the `b/` copy (new test and fixture files exist only in `b/`).
3. After each entry: `cd $S/next-<your name> && diff -ruN a b > "<this folder>/<NN>-<short-name>.patch"`, then copy `b/.` over `a/.` so the next patch stacks on it. `NN` is the entry's number, two digits. Patches apply with `patch -p1` from the repo root, in ascending order within your entries.
4. Check the patch with `patch -p1 --dry-run` against the live tree for your first patch (dry run only).

## Rules

- Test first: language-agnostic JSON fixture with expected values from an analytic formula or a third-party oracle (manifold-3d, three; a Python cross-check is fine), a Rust test and a TypeScript oracle test beside the existing ones, all inside the patch.
- The result must compile once applied: check every signature, import, match arm and caller repo-wide as a compiler would.
- Say what was adjusted in the result (report/notice with English and German text); never adjust silently. Follow the existing report and refusal patterns.
- Keep refusals only for input without a sensible answer. If a correct adjusted result is too large to do well now, leave the refusal and write why in your notes.
- No compatibility layers, no comments inside definitions, docstrings start with an emoji, paths under 256 characters.
- No cargo, builds, `repo` commands or git commands that modify anything.
- Notes per entry go in `<NN>-<short-name>.md` here (what changed, files, packages and tests needing a verdict).
