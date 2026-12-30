# Single-choice clear appearance

Clearing a non-multiselect choice now creates a fresh normal appearance even when the value becomes empty. The mutation retains an existing widget's rollover and down appearances. It allocates a form ID absent from the source snapshot, so an unrelated form with the old fixed `Ap{page}_{widget}` name is not overwritten. If the appearance cannot be generated, the clear returns an error before any mutations escape; this includes a missing usable font. Multi-select and nonempty fills retain their previous path.

## Independent reference

`choice-clear-oracle.py` constructs a real selected combo, adds a selected `/I`, and creates two copies that both omit `/V` and `/I`: one retains the old normal `/AP`, the other uses PyMuPDF's regenerated cleared appearance. pypdf verifies the field and appearance dictionaries and both readers reopen the files; PyMuPDF renders the widget and the two pixel outputs differ. This is a controlled negative showing that value/index cleanup alone does not ensure the appearance clears. It does not execute the product or assert a general rendering rule for arbitrary widgets.

## Source path and verification

Before the change, `✏️editor/🖼️page/✍️authoring/🦀️.rs::fill_form_field` chose no display for an empty selection and therefore emitted no new form or widget appearance. Lift `🔨️modules/⬇️lift/📚️catalog-and-page-mode/🦀️.rs` explicitly omits `I` from retained extras; `🔨️modules/⬆️lower/📚️catalog-and-info/🦀️.rs` emits no `I` and omits `V` for empty values. This source trace is not a real product Save/reopen proof. The new normal-action regression checks exact clearing, collision with a pre-existing form ID, preservation of rollover/down, and no-font atomic refusal; it has not executed.

Pinned Rust `--test -Zno-codegen` typechecked exact extracted clear guard, unique ID function and appearance update against tiny stubs; it did not run assertions or typecheck the entire workspace. The pinned compiler parsed both changed product Rust files. The independent pypdf/PyMuPDF clear comparison and seven prior SQLite choice cases passed. No native build or browser was launched. Actual Save/reopen, real undo, multi-widget behavior, absent-font UX and the empty export versus clear action ambiguity require further evidence.
