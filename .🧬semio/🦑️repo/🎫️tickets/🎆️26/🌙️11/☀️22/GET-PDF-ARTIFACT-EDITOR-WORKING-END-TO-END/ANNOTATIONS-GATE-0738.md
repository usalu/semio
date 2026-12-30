# Annotation and link release gate

The static acceptance runner can run `--gates annotations` as separate English and German jobs. Each creates its own neutral source PDF, opens it in the editor, adds the eight annotation kinds from the authored command rail, checks undo and redo, and requires visible refusal for an invalid kind. Both PDFs downloaded before and after reopening must pass the annotation inspector.

The inspector now identifies each authored link by its rectangle and asks both PyMuPDF and pypdf to verify the URI or exact second-page destination. The historical inspector accepted a neutral control whose new internal link had been moved to page three. The strengthened check rejected that control and accepted the two retained English and German browser downloads. The five other rejected evidence shapes include a missing second export and a missing internal-link row.

The localized plans and positive receipts failed before integration. The updated 63-test focused Node acceptance suite passed, along with seven independent SQLite cases and Bun syntax checks. The browser gate is pending against the exact current candidate.
