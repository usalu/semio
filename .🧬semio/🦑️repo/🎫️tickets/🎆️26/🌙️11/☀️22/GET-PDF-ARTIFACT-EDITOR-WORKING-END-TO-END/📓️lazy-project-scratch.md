# Lazy Project Scratch Ownership

Lazy project spill directories now use the same PID-stamped managed scratch API as witness strings. Normal close and process exit release default scratch; interrupted processes leave owner-stamped directories eligible for the repository scratch sweep. Explicit directories retain their prior `remove` behavior, and a failed default spill open removes its newly created directory when removal was requested. This change does not remove existing abandoned operating-system temporary directories.

The language-neutral fixture covers explicit `remove` true and false. A focused Bun test observed PID-stamped default scratch, actual spill round-trip, and normal close; an independent Python filesystem observer checked default and explicit directory/sentinel existence. The test passed with 13 assertions. No build was run.
