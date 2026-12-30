# Pages custom-domain handoff

On December 28 at 03:40 UTC, the installer dry run against the actual Pages checkout found 241 projected files and 120,546,937 bytes, with zero updates or removals. GitHub’s current custom-domain configuration stores the same hostname without the trailing newline. The previous installer rejected that checkout on the next handoff because the control file’s digest differed.

The installer preserves the exact bytes of a same-host CNAME in LF, CRLF, and no-newline forms and records that digest. The new-file spelling remains the canonical LF form. A host change or byte change after planning is rejected. Neutral handoff and guard cases plus SQLite-backed guard and rollback checks passed. The checkout was exercised through dry run only.
