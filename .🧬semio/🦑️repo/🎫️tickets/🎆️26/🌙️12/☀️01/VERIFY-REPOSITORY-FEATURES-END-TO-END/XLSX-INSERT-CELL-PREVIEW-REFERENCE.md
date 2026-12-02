# XLSX Insert Cell Preview Reference

The language-neutral cases define physical parent and insertion coordinates, created cell paths, and an implicit-successor restoration. They cover new-row and existing-row insertions around text, comment, and foreign element nodes.

The independent jsdom reference reads each XML worksheet through an in-memory fflate ZIP, constructs the cold edit by DOM insertion, and separately reconstructs a preview layout from unchanged source nodes. All three cases passed: full serialized worksheet equality, created paths, unchanged source, and inverse DOM restoration were checked. The implicit-successor case checks that removing its unqualified `r` leaves other attributes in their original order and retains the child text.

These synthetic worksheets and the ZIP member are a reference for physical XML behavior; the ZIP is not a complete XLSX package and no Excel interoperability is claimed. Serialized equality is measured after parsing, so it does not assert preservation of the original source bytes. The reference does not invoke production InsertCell and must be paired with production integration coverage.

## Scalar InsertCell routes its undo address through the sparse preview

`prepare_cell_insertion` now clones the worksheet only on the array-inverse branch. For scalar insertion it derives the created cell's undo address from the borrowed worksheet and the insertion patch. A restored implicit successor is represented as one exact cell replacement in the preview, while the applied document diff still removes only its coordinate attribute. The create-array forward and inverse branches retain their existing preview rules.

The fixture's implicit successor now places `r` last, matching the authored placement restored by RemoveCell. The fflate and jsdom reference passed all three cases and checked whole XML equality, narrow attribute order and inverse identity. The isolated Rust harness tested the actual parent and created-path code against those neutral fixtures and passed all three. `git diff --check` passed and `repo limits` reported zero over, with base mutations at 3967 of 4000 active lines. The full crate and browser gates have yet to run on this implementation.

Shared restore still uses a clone-backed validation sequence. Its retained and funded implementation will need a sparse header edit representation so it can compose exact nodes and typed attribute changes into one worksheet view.
