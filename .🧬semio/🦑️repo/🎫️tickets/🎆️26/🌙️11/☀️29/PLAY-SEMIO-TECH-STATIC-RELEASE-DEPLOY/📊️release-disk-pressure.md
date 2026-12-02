# 💽 Release Disk Headroom Audit

A lightweight statfs read showed 23.15 GiB available. The dependency image \`.cache/b/d/fixed.dmg\` held 32,477,753,344 allocated bytes and had been written within a minute; it is in use. The rust and products images held 11,399,618,560 and 12,054,470,656 allocated bytes, respectively; neither is a safe manual deletion candidate during the release. \`repo capacity status --lang=en\` reported 20,424 MB swap in use. Swap is managed by macOS and no supported, safe way to force-reclaim it during live work was identified.

The active frozen source snapshot \`~/.l/3f08/sp/p\` has a lane lock. The three current \`.cache/s\` snapshots have holder directories. Old \`~/.l/3f08/s/repo-2\` through \`repo-5\` have no visible lane lock; their receipts are 2.5–17.5 hours old, below the snapshot policy's 24-hour retention. A missing lane lock alone does not establish that no resident service uses the tree, and APFS clone file block counts do not measure blocks uniquely reclaimable by deleting it. No lane was removed.

The archive \`.cache/deploy/site-20261125T134801Z.tar.gz\` has 597,467,136 allocated bytes; its owner and retention are unverified and it is far short of several GiB. Two targeted old cache probes found only 438,272 bytes in \`~/Library/Caches/semio/staffage-dwg-target\` and 135,168 bytes in \`~/Library/Caches/pip\`. The available image inventory reported 13 mounted images; they were not detached.

\`repo cache gc --reclaim=<size> --dry-run\` is the documented, lease-aware route for finding additional eligible oldest cache entries, but its broad walk was not run during the active release. The previous retired/undeclared dry run reported only 16 KiB, as provided by the release owner. No files or volumes were removed.
