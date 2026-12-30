# Slow-start restart save barrier

The slow-start notice appears after 30 seconds when the startup detector still sees an incomplete surface. A partially mounted root with an aria-busy element can satisfy that condition. Its restart action previously called location.reload directly, bypassing the semio:before-update save barrier. It now calls the existing reloadWhenSaved handler, which waits for registered work and offers a retry if that work rejects.

The focused DOM harness invokes the actual boot handlers with a partially busy root. Before the fix its pending-save assertion failed because reload had already occurred. After the fix it confirms no reload while pending, a refusal notice on rejection, and one reload after a successful retry. The existing boot suite and the new regression passed together: 44 tests, run 20261229T204420864Z-72391-38b8dh. This harness establishes handler behavior; it does not demonstrate a particular live Draw document losing data or replace a browser journey.

Changed: 🚀️boot/🟨️.js and 🚀️boot/🧪️tests/slow-restart.test.ts. No build, worker, native-source or receipt changes were needed for this finding.
