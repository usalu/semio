# Annotation Colour Oracle

The fresh create journey sends explicit zero red, green and blue values for the `Rail note` annotation. Its saved PDF contains that exact note with `/C[0 0 0]`; the highlight has `/C[1 1 0]`. MuPDF 1.26.7 returns the note stroke as the list `[0.0, 0.0, 0.0]`, while the oracle compared it to a tuple. The existing native law `guarded_annotation_and_form_edits_refuse_and_black_is_a_colour` separately checks explicit black against the default. The recorded failure was therefore in the oracle's sequence-type comparison, not the saved color.

The oracle now uses its existing tolerant numeric sequence comparison and also checks the `/C` of the unique named note and highlight through pypdf. All 14 create checks passed on the actual fresh saved file. Two controlled copies with the note color omitted or changed to yellow both failed the black check. No product source, Cargo or browser run was changed or launched.
