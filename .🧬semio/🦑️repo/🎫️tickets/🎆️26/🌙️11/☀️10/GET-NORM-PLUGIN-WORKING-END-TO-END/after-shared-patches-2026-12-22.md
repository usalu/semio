# After the fifteen shared patches (in the live tree since 07:03, 2026-12-22)

Adapt your norm to them, still without cargo until the coordinator calls you.

1. **Status order:** `⚖️compliance/🚦️verdict-order` owns it (`severity`, `governing_check`). Replace own copies of the order and pickers that go by utilisation, including outlines.
2. **Colour:** no colour from the ratio alone. Use `verdict_tone` and `part_tone`; your places are listed in `shared-suites-2026-12-22.md`, section "Status order: one source". A ratio without a check may keep its own colour, but must not look like a verdict.
3. **`binding_at_ratio`:** a part is `pass` only if its check is. Remove own workarounds, update your scene fixtures by reasoning, not by accepting output.
4. **Late citations:** `CheckResult::ndps` is private; read with `ndps()`, add with `result.citing(&[..])`. Never change status, utilisation or explanation after `build()`; never soften a fail.
5. **Own assumption:** a registry row whose value no standard gives has `ownAssumption` with reasons in English and German instead of a norm source. "Source not yet found" stays a norm value, `unverified`. Candidates per norm are listed in the same report.
6. **Registry:** edit only the JSON, then run the generator (`🔖️ndp/🏭️codegen/🐍️.py <registry.json> <…/🗃️table.rs> --check` first). Never edit a table by hand. Order: EN 1991 first; it reports when it is done.
7. **Unreached tests:** 22 `.rs` files with tests are included by no crate and never ran (DIN 16798, VDI 3805, ISO 16757, DIN 4108, EN 1993, EN 1995, EN 1996, EN 1998, EN 1999). The list is `unreached-norm-tests-2026-12-22.tsv` (written by the shared Rust agent). Wire yours into the right crate; if a file is obsolete, say why before you delete it. A test that fails once it runs is a finding, not a reason to leave it out.
8. **Report counts:** every Rust verdict names tests run against tests counted. 0 run, or fewer than counted, is not green.
9. **No search through the whole Git history** (`git log --all -S…`, `-G…`): one takes 1.2 to 1.4 GB without a reservation, as much as a cargo check. Look for lost code in this order: `~/semio-rescue/`, `.cache/f/lost`, then `git log -5 -- <one path>` with `git show <commit>:<path>`. If only a history search helps, narrow it to one path without `--all` and run it through `repo capacity run --memory=1500 --`.
