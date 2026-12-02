# Resource Oracle Audit

Saved and reopened state-resource files retain GSnew, Pnew, CSnew and MCnew in the page-tree root resource dictionary. The page has a separate resource dictionary for names used by its content. The exporter deliberately stores all document resources at the page-tree root; the document lifter visits branch resources. The oracle now verifies all four root entries independently through pypdf and MuPDF in both present and absent states, retaining its page-local checks.

The saved, redo and reopened artifacts passed the present check; the original fixture passed absent. The old undo file failed absent as expected because it still contains GSnew. A negative file produced by pypdf with Pnew removed passed the old oracle but failed the revised one. The temporary negative file was removed.

The annotation fixture has five page-one PDF entries: four annotations and one link in MuPDF, matching the five pypdf entries. Page two has three widgets, independently agreed by both readers. No browser or Cargo run was made.
