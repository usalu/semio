# Reserved Paste Route and Worksheet Work 8

The worksheet route candidate now combines the reserved request's exact Store read with the newer packet episode checks. Indexing and presence lookup both check the original funded turn and qualify the request's Store read. A presence result is accepted only while the same route episode remains held. Cancellation releases the probe and index using the original packet without requiring a current Store revision. The ordered cleanup still closes the probe before index and packet custody.

The complete Worksheet Work-8 fixture initially stalled at turn 7, before the first physical worksheet scan. The parent had reserved a phase-transition Work unit even while the directory was still reserving its payload page. After the authority check and parent reserve, the directory saw six units for a seven-unit child operation. It returned the same empty progress repeatedly. The fix lets the directory use the remaining funded turn until it has initialized the final slot. A separately paid turn advances the parent phase. The latest candidate also preserves a directory close receipt independently of its reported Work.

## Verification

- `20261212T224903559Z-87682-s0a8bh` recorded the initial stall through turn 1,999 with no physical scan.
- `20261212T224939605Z-88522-75rieo` passed the strengthened native fixture after the fix. Its eight-unit limits cover worksheet index construction, presence lookup and final cancellation cleanup. Setup and some underlying native packet operations use larger turns in this fixture. The test also verifies no repeat scan, exact route restart refusal, and cleanup after staleness and cancellation.
- `20261212T225003704Z-89057-hsjpn1` compared all six physical presence results with independent SQLite. Both chose the first duplicate cell and the same three vacant destinations. The exact changed source hashes are in the generated `worksheet-route-compose/inputs.json` manifest. The test uses modeled framework and Store types around the staged source, and no product route currently calls this candidate.
- A separate browser command-funnel fixture passed all 18 cases after replacing a fixture URL with a static JSON import and mounting the window the camera test referred to. The four delayed Paste owner-change assertions passed. The related operation-fault test file still had 14 failures in the combined run, primarily diagnostic detail mismatches. Neither file exercises the actual published browser XLSX workflow.

## Remaining integration

The reserved paste driver still needs to join the exact held route and qualified presence to the bounded XLSX mutation and publish it through the mounted Store. The payout action cursor now stages the grant, Work and its proof through publication, while parent cancellation and recovery still require execution. [Ingress cursor evidence](ingress-ack-action-cursor-stage.md).

Fleet publication remains unverified. The archived ingress candidate matched 91 local preimages during the read-only audit, while newer isolated sources matched only 48 of 91 and 52 of 91. Applying the archive onto either working overlay would discard newer content. The local worker remained at repo-mcp stage 2 of 5. [Replica publication audit](retired-worker-stage-publication-audit.md).
