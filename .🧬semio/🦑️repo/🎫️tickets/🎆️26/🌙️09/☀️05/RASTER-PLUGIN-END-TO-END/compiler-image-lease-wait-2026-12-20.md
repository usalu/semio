# Compiler image lease wait

## Corrected live diagnosis

The earlier `PID/q` entries were queue-position projections, not observed kernel holders. Read-only macOS `F_GETLK` found PID 68579 holding the journal exclusive and PID 10783 holding the mapping shared. The registry showed 10783 waiting for the journal and the last activity on 68579 was the mapping acquisition (runs `20261220T065711984Z-39979-amlyy2`, `20261220T070056205Z-46474-zkg8d4` and `20261220T070118973Z-47695-e8pgut`). This corrects the earlier same-process interpretation below. The previous graceful cancellation released its queue position. It did not release this physical journal lock.

The test fixture reproduced a registered waiting head displayed as a holder before the patch (run `20261220T065932493Z-43376-fsik77`). The TypeScript and Rust report projections now prefer actual registry evidence for those tickets. The neutral fixture checks a real same-process holder remains visible, using independent SQLite for expected blockers. The status and fairness suites passed 28 checks (run `20261220T070025299Z-44664-9aofjv`). The equivalent Rust fixture still needs a native run.

The proven mapping-reader worker was cooperatively canceled, then its supervisor spawned a new reader (run `20261220T070151463Z-48895-89d265`). The proven journal-writer worker was cooperatively canceled while its journal remained unchanged, leaving its supervisor alive (run `20261220T070233414Z-50579-spq9wt`). Fresh physical inspection confirmed replacement workers reacquired the same opposing locks (run `20261220T070245768Z-51191-45h9dn`). The runtime recurrence still needs a source fix. Repeated process cancellations alone cannot settle it.

## Earlier observations

The React boot stage reached compiler source preparation and successfully opened the parent image. It then waited for exclusive native storage journal custody during image healing.

At 06:15 UTC, `repo leases status` showed that dependency preparation PID 21966 held an exclusive lease for the requested resource under token `q` for 1,103 seconds and was also the first exclusive waiter for that resource, under token `282`. The process exited before any intervention. On the next observation, the next dependency preparation process, PID 22813, held the same exclusive lease under token `q` and also waited for it under token `279`. The browser stage remained behind that holder. See observations `20261220T061548970Z-68133-ec82dr` and `20261220T061626730Z-69482-6zcbpk`.

These observations identify repeated same-process contention in dependency preparation. They do not establish which holder callback causes the second acquisition. No shared process was signaled, no lease record was edited, and no image was altered. The browser remained alive.

A one-second native stack sample of dependency process 22813 showed Bun in native event polling and worker waits without identifying the JavaScript callback (probe `20261220T062013442Z-76905-o27scj`). The journal investigation did not establish a safe owner-level reentry change. [Journal reentry investigation](journal-reentry-investigation-2026-12-20.md)

At 06:22 UTC the ticket-owned React root was interrupted after rechecking its child identity and live journal wait. Its supervisor canceled the boot child and returned exit 130. The subsequent lease census showed the browser grant and queued journal claim had gone. Sibling dependency preparation still held and awaited the same journal. The local native test, local WebAssembly build and fleet lock query remained live.

At 06:36, after the exact local dependency-preparation job had held and waited on its own journal token for more than 38 minutes, its managed launcher received SIGINT (run `20261220T063630491Z-9931-zu4b3o`). The parent OS MCP service stayed alive. The original process and claims were gone on the next census, and the next bootstrap process acquired the same writer then queued behind its own token (run `20261220T063638649Z-10214-yoz7wo`). The journal had not changed during the observed contention.

The added scoped diagnostic distinguishes actual async transaction recursion from independent same-process contenders. Its four focused tests passed (run `20261220T064020219Z-15880-yo6kdv`). Existing processes loaded earlier code. The live same-process condition has not proved that it originates within the guarded scope.
