# PDF Page Inspector Import

The `semio-s-artifact-stdio-pdf-page-editor` crate mounts `page` at its root and has no root `standards` module. The inspector imported `PdfActionKind` and `PdfOpenAction` through that absent root. Its existing `semio-s-artifact-stdio-pdf-snapshot-2` dependency exports both through the snapshot model; the inspector now uses that dependency, as neighboring page modules already do. No other active production `crate::standards` reference was found in the page subtree.

Static inspection verified the dependency, module and type re-exports; `repo limits` passed the changed file. No Rust build was started; the coordinated playground retry is the compilation check.
