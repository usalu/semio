# Cursor source-turn admission

The live cursor mounts 📽️source-turn.rs but the file was absent during the Editor retry investigation. Both requested retained cuts (438cb63f62c8 and dcdfb15d3336) predate the extraction: their cursor sources contain neither PreparedDiscovery nor PreparedExpression. None of the seven local retained cuts contains the extracted file.

The cursor parent is claimed by codex-17707728, who is actively changing the projection logic. No reconstruction or stub was introduced. Blocker g1-m15-660 records the missing atomic publication. Source admission and behavioral validation remain pending the author’s complete extraction.

Read-only mesh probes at 12:23 UTC found the file absent on `g1-m16`, `g1-m22` and `g1-m14` in runs `20261228T122359733Z-15356-9qw75h`, `20261228T122359732Z-15357-ix47a2` and `20261228T122359732Z-15358-jdgmtc`. There were no source bytes to recover from those checkouts.

The source owner published the 5,793-byte module at 12:34 UTC. The release-cut landmark check passed in `20261228T123528308Z-47427-s70pqj`. The Rust preflight admitted both cursor manifests in `20261228T123535415Z-47863-zied3c` and measured the production cursor closure at 178,850 bytes, five files and 1,677 active lines. Blocker `g1-m15-660` was resolved for the missing source. The component release (session `63017`) and Editor/Graph retry (session `40465`) were submitted. Native type checking and publication remain pending.
