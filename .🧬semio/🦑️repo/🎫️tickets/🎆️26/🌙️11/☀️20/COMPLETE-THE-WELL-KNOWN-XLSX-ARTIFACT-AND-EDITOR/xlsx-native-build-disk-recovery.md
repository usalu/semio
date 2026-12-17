# XLSX Native Build Disk Recovery

Preserved 277 terminal log files from the ticket's generated root, all with December 11 or earlier modification times. The archive retained bytes and modification timestamps. Each archive member was independently rehashed and each raw input was checked again before unlinking. An open-file inventory ran before and after archive verification. The tool skipped files outside the exact census, symlinks, hardlinks, concurrent changes and open holders.

The archive is 235,593,570 bytes, SHA-256 c12a9bdcb3ff5e6949454acbaac60508d0c65cfbe3bcec35ad738490b0c01641. Removing only its verified raw copies reclaimed 2,660,298,752 allocated bytes. The subsequent repository capacity sample measured 9,121,124,352 bytes available, above Cargo's 8 GiB admission floor.

The focused original-driver stage contains 30 exact source preimages and the longest physical staged path has 222 UTF-16 code units. The preimages were verified again before refreshing its isolated tree. See [the retained logs](🗑️generated/xlsx-terminal-logs-through-dec11.tar.gz), [the per-log hashes](🗑️generated/xlsx-terminal-logs-through-dec11.sha256.json), [the raw-copy deletion record](🗑️generated/xlsx-terminal-logs-dec11-removed.json) and [the focused stage](🗑️generated/pd/stage.json).

The focused pd run reached Cargo ingress and finished exit 1 at the disk floor. The stage clone consumed the available margin and no test ran. I retired only the older ew overlay from terminal run 90009 after obtaining its exclusive physical stage lock and checking for mounts or open handles. Its original five stage inputs remain in the ticket. This recovered no measurable host space. The reported free space was 7,181,971,456 bytes before removal and 7,174,418,432 bytes after. The current pd overlay and broad peer caches were preserved.

See [the focused run](packet-driver-stage-status.md), [the older overlay audit](ew-overlay-retirement-audit.md) and [the scoped retirement record](🗑️generated/ew-overlay-retirement.json).
