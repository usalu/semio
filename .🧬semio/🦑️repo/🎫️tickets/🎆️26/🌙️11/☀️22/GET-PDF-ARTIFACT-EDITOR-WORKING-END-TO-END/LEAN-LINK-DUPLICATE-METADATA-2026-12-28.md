# Duplicate component metadata in the lean link

Rel50 reached its final link and failed in `wasm-component-ld`: the custom section `component-type:…actor-with-all-of-its-exports-removed` held more than one encoded world.

- Observed: in `semio-plugin-abi` exactly one bitcode unit (cgu.09) carries the section (`rlib-section-owners.py`).
- Reproduced with three tiny crates (`🗑️generated/section-dup`): with linker-side ThinLTO the section holds 2 copies, with `--mllvm=-import-instr-limit=0` it holds 1. ThinLTO function import copies the custom-section metadata of the source module.
- Fix: the lean profile (`final-only-component-profile.cjs`) passes that flag. Cost: no cross-module inlining at link time; its runtime effect is not measured.
- The full ThinLTO link (Rel51) was refused by memory admission: 6,143 MB needed, at most 5,327 MB obtainable.
- Rel52 linked, but the component was 575 MB: 349 MB of it is the debug `name` section, because Cargo hands the final crate `strip=debuginfo`. The profile now passes `strip=symbols`. The code itself is 206 MB, against 218 MB in the published core.
