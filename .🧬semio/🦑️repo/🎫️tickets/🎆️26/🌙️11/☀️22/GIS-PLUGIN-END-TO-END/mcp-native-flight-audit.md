# MCP native preparation flight audit

The unheld prototype staging route in dev/🟦️.ts:277–314 already computes an identity before heavy staging and passes it to the cross-process scheduled invocation. Its key covers the resolved workspace and manifest, mode, Cargo source closure, managed compiler, and declared sanitized environment. The flight rechecks source identity after the scheduled work. The separate staging exclusive key serializes capacity admission; it is not proof of result reuse.

Identity is intentionally unavailable for unknown inputs, missing prerequisites, certain compiler overrides, fingerprint failure or bounded timeout; the flight then executes independent work. The release held-checkout route does not use this flight. Downstream publication admission and verified executable copying retain their own receipt checks. Neither an equal manifest nor a capacity label proves equality of source identities and receipts.

At the read-only inspection, 20261220T184548270Z-82103-evmg94/output.log contained 167 lines: an initial PublishedArtifactAbsent on line 5 and repeated capacity waits behind MCP staging. It contained no source identity, preparation identity, fingerprint or changed-input diagnostic. This does not establish a successful key, fallback reason or timeout for that process. No change or process interruption was made.

Evidence: 20261220T190935943Z-12274-9iwkpf, 20261220T190942560Z-12901-2q2tss, 20261220T190947439Z-13377-ybpm8m and 20261220T191026053Z-17154-os6i8g.
