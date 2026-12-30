# GIS lifetime import

The shared entry owns `onDocumentExit`; GIS boot already uses it. Updated the GIS lifetime test to import the same owner after the former variant-local module was removed. The focused Bun test passed one test and five assertions for cached pagehide, final disposal and listener removal. No native build was started.
