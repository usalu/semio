# Git-visible untracked file preservation

A read-only Git status and metadata comparison identified 5,672 Git-visible untracked paths outside generated directories. Prior archived metadata matched 4,802 paths. The remaining 870 were regular files with bounded sizes, including 761 without a matching path receipt in the compared sources and 109 with changed metadata. This comparison does not enumerate Git-ignored files. Run `20261227T082013812Z-13352-cru4r8`.

All 870 selected files were captured in `~/.local/share/semio/replica-recovery/g1-m12-20261227-untracked-0820`. The selection was captured as nine independent scopes using the existing protector. Capture read 3,872,110 bytes, slightly above the earlier metadata estimate as files changed during the interval. The independent readback checked all 870 SHA-256 values against their recorded capture and current source, verified archive directory permissions and found no changes in these paths after capture. Runs `20261227T082106373Z-16547-37m43h` and `20261227T082122986Z-17420-b33l7m`.

At the last exact state read, g1-m12 sync remained deliberately off, source trust lacked a verified timestamp and the build-agent still waited with no PID. The Git index, rebaseline marker and published g1-m12 head matched their pinned checksums. Runs `20261227T082022108Z-13848-x9zeuy` and `20261227T082037617Z-14846-zu3csp`.
