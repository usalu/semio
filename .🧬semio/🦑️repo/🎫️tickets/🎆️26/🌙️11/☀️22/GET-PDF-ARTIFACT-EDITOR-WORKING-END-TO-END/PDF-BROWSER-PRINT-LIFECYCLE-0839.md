# PDF browser print-frame lifecycle

The browser print host now settles failure and removes its owned frame if the platform rejects focus or printing, the frame reports an error, the render frame fails to load within 30 seconds, or setup cannot append it. A late load cannot open a dialog after a failure. The success path still opens print only after the current frame loads and removes the frame on the browser's afterprint event. The load deadline is cleared before attempting to open a print dialog.

The exact host implementation was exercised through a deterministic DOM and timer boundary without invoking an operating-system print operation. The old implementation passed the normal and missing-print-facility controls. Six controls reproduced thrown exceptions, rejection, unresolved work or late print. The patched implementation passed all eight language-neutral lifecycle cases. SQLite independently checked success, print attempt and cleanup counts. The scoped whitespace check passed.

This change is in shared frontend source. The installed Pages milestone still contains its previous browser bundle, and browser print behavior and large-page responsiveness require a fresh exact build. [Host lifecycle test](pdf-host-print-lifecycle.test.mjs).
