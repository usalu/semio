# Browser store archive and custody tests

Archive cases now reserve and create the document under its custody lock, supply the permit to writes, and purge through the current reserved-retirement API. They retain the existing checks for stale epochs, absent and invalid archives, quota, duplicate saves, deletion and restoration. Custody lock mocks now use the generic Web Locks callback contract. The sweep test uses a real in-memory store with only its page method overridden.

Native Bun passed all 15 archive and custody cases. After the sweep fixture was changed to use the real store, its two cases passed again. The focused TypeScript fallback passed the original three updated files with zero errors; the final sweep fixture also passed a repeat check with zero errors. Other browser-store preview diagnostics outside these three files remain. No production helpers were removed.
