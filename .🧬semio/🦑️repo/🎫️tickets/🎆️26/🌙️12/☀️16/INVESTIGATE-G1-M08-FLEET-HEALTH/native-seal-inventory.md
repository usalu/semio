# Native Seal Inventory

Read-only inventory of named code-store snapshot records. It compares the bytes currently at the installed native binary path with seal entries; it does not prove that the file is the same inode the running daemon mapped at startup, validate each seal schema, or establish that a matching payload is intact.

Binary SHA-256: `b39454b64376090b24a88978446bf9127c9fbf0cead60279c4c986d41c90d6af`; file stable while hashing: True. Named snapshot directories: 532; readable matching-name records: 13; unreadable or invalid: 519.

Matches: [('8c3af72fb2f5f6ef410463117b620f0206767c38b6978132433497c21094fdf6', ['bin/repo-darwin-aarch64'])]


At 20:35 Ajv validated the matching record against the current `SealedCode` schema and a streaming read verified that the 80,493,408-byte stored binary payload matches its SHA-256, which also matches the currently installed path. This validates that binary entry only, not the entire snapshot or the executable inode mapped by the running process. The inspected daemon sets the unsealed flag only at startup; a previously failed check can therefore persist after a seal appears. A replica restart could allow publication of still-unreconciled local edits, so it was not triggered while the incoming queue and preservation audit remain incomplete.


A subsequent read found that the matching snapshot lists exactly one file, the native binary just checked. Thus the independent schema, byte-count and digest checks cover all listed payload files at those observation times; they did not lock the record against concurrent change or establish the running process inode.


At 21:18 the inspected publish-ground policy required 90% of the corrected manifest register once at least 1,000 entries are tracked, rather than an empty apply queue. The latest attestation reported 405,107 files, 383,081 manifest rows, zero judged missing/extra, and journal basis, while over 35,000 incoming events remained. These are point-in-time fields and may not be the exact inputs used by the running generation, but they make it unsafe to assume that a normal restart would keep publishing blocked until every pending path is reconciled. The current receive-only guard and conflict hold were left in place.


At 22:06 the matching seal file reported mtime and ctime 13:21:47 UTC, earlier than the current daemon lock start time of 16:11:45 UTC. This weakens a simple assumption that the seal was created only after startup; timestamps on the mounted store do not prove availability or successful reads at daemon startup. A transient store read or a different executable mapping remains possible and unproven.


At 22:06 macOS `proc_pidpath` for PID 9711 reported the installed native repo path; the current file at that path stably hashed to the verified sealed payload SHA. This is path evidence, not proof the running process mapped the current inode. The current startup source computes the executable hash and checks for a matching target entry in a validated seal; a failed check sets `unsealed` at startup. No restart or signature-policy change was performed.


At 23:51 current daemon source showed `code_digest()` finalizes the hash even if opening the executable or reading it fails, potentially producing an empty or partial digest; `sealed()` then rejects a nonmatching digest. This is a plausible transient-startup explanation, not evidence that such a read failure occurred for PID 9711. The source also constructs the native target as `darwin-aarch64`, matching the preserved seal path on this machine. Any retry must remain subject to the same seal and conflict protections.
