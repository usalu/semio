# Offline test dependency restore

The existing ticket setup restored fake-indexeddb 6.2.4 under 🗑️generated/offline-api-deps with its generated package and Bun lock; the workspace lock had no fake-indexeddb entry. The existing offline-browser-owner.test.mjs suite resolved the restored package and passed all 10 tests through repo tools exec --light node. No checkout configuration changed.
