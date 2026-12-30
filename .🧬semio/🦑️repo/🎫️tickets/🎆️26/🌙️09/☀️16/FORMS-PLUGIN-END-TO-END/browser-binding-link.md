# Browser writer release linkage

The actual Forms React entry prelink 20261227T100235173Z-84206-axy7ld traversed 2317 modules and refused the close-document import: releaseBrowserDocumentBindingV1 was requested from the library shell hook, which did not export it. The canonical browser-documents owner already exports the same live writer release function. The close consumer now imports that owner directly, retaining its exact release semantics and error handling.

The neutral browser-binding-link.json fixture and the independent esbuild production-import/export check passed in 20261227T100449143Z-88264-xrtaao. This focused test does not execute browser handover or the full entry link. No build was started.

The full canonical Forms React prelink subsequently passed all 2317 modules with zero problems (20261227T100357344Z-86713-r8ctzx).
