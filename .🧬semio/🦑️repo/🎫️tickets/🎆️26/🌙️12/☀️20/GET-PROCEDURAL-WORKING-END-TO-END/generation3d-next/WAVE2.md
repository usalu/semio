# 🌊️ Wave 2: one feature, one patch, on top of the stack

Follow `README.md` (patches only, live tree untouched). In addition:

- Base: the whole stack as `apply-all.sh` lists it (3d and 2d entries), applied to a scratch copy. Your patch is the next number in the range given to you, and you add `3d:<name>?` to the script's list.
- **Before writing anything** check what the live tree already has for your feature (other machines add code all day): grep operators, engine methods, catalogue entries. Extend it, never duplicate it; say what you found.
- One patch per feature, small enough to review by itself. Direct and retained (editor) path run the same brep function; notices through patch 00; progress and cancel on anything expensive; English and German.
- Test first with a third-party oracle under Node and a Rust test.
- Another agent may add patches while you work: at the end, rebase onto the current list and run `sh apply-all.sh --check` from the repo root (it only writes a temporary copy) until it passes.
- A fresh agent reviews every patch before it counts: state in your note exactly what a reviewer should check.
