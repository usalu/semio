# Sphere cavity renderer source custody

Renderer run `20261230T170339218Z-38271-0j6gk8` failed before executing tests because analytic section imports missing `../🌐️sphere/cavities.ts`. At inspection, the local sphere folder and all three local captured source snapshots lacked that file. No active sphere/analytic claim appeared in the claim listing. The renderer test claimant knew no source owner and uses a ticket-local throwing stub.

Authenticated fleet reads returned differing shared worktree bytes: g1-m01, g1-m02, g1-m06 and g1-server had 2,959 bytes, SHA-256 `1b5f47cd17dcfff70f72eb1cd21679d9a7a2e6fcbcb9d385781fd5eddb5d4d70`; g1-m21 had 5,615 bytes, SHA-256 `21d792da33ec6c3e911fd52e5f5cdce1c85b99b39dc864e52fb0aec5c3dc7a3a`. The m21 observed modification time is later, but that does not establish authorship, ordering in the replica journal, or a coherent authoritative batch. The m21 version adds optional `crossings` and imports `disk-difference.ts`, which is also absent locally.

Both versions export the same `SphereCavitySection` name and `sphericalCavityCap(view, projection, body, cavity)` signature. The live analytic caller passes `(view, projection, section, brep.sphereCavities)`; the placed solid and drawing view modules import the type for their optional `sphereCavities` property. These signatures alone do not prove semantic compatibility or identify the current implementation.

The managed replica conflicts listing had no entries for either cavity or disk-difference path; `repo replica restore --path ... --dry-run --json` found zero deletion candidates. These results do not prove a put sequence. No source was restored, and no renderer rerun was started. Fleet blocker `g1-m15-685` records the divergence. The geometry owner must identify the exact coherent source and dependencies; authenticated peer reads and timestamps alone do not establish that authority.

## Published authority and local recovery

Reading the published journal changed the recovery decision. The bounded read in `20261230T171352273Z-64542-mi34rf` followed advertised heads from eight relevant origins and found the server's seven-member change set `1798648206959-000000-g1-server`. It published the 2,959-byte cavity module and its missing 430-byte neutral fixture. It found no later published put or deletion for either path and no published `disk-difference.ts` at the questioned location. The distinct peer-local module remains outside this recovery.

Both absent files were restored from their exact content-addressed published blobs in `20261230T171437080Z-66022-3xqimo`. The repair verified SHA-256, size and local relative dependencies before exclusive installation. It did not overwrite files or change the other five paths in that journal set. The normal renderer React config passed all six recovery tests with the real sphere dependency in `20261230T171521620Z-67781-a303un`. The sphere cavity suite passed six tests using its Three.js oracle in `20261230T171542060Z-68746-4vnrco`, and the ordinary sphere section suite passed four in `20261230T171556164Z-69521-z9j1b6`.

The managed daemon still reported a stale publication backlog. Local restoration and registered renderer verification do not establish that every peer has converged to the same current bytes.
