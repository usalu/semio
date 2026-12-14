# GIS Native Publication Source Check

The native receipt watcher previously treated a publication as ready if its reported build time was newer than the generated icon source. That allowed a receipt to look current while omitting the icon source or containing a different changed source. It also did not require the executable to be present.

The watcher now reuses the native Cargo receipt parser and full source freshness check. It requires the executable, the generated icon and current gateway job implementation in the receipt, and all recorded sources to exist and satisfy the owner's observation rule. The existing managed launcher selects the executable when the smoke starts. A bounded subprocess owns the disk reads and emits the same publication event as before, so an unavailable store leaves the existing recovery and smoke watchers waiting. This is the repository's timestamp-and-closure check. The authentic gateway smoke still verifies actual Map and Terrain behavior.

Seven physical fixture cases passed in `20261213T000950601Z-72628-0qdis1`, including a changed transitive source, changed gateway source, omitted required sources and missing files. The syntax check passed in `20261213T000950601Z-72627-lgs7py`. The real bounded receipt probe in `20261213T000950604Z-72626-t3jgbm` emitted no publication event.

The separate `repo-mcp:build:release` target publishes a canonical native command and release-source receipt without changing the user installation. Its normal command returned exit 75 on dependency-store observation before compilation. The previous installation dry-run tool call also reached its 300-second timeout. The capacity gate fixture now uses the real policy-sized 512 MiB tool-query route. Registered source check `20261213T000745063Z-71960-b2vi9o` confirmed the fixture exercises that operation, since an explicit memory option selects the generic command instead. Neither the full gate nor a new launcher has executed.

The signed release, receipt and recovery watchers, named JavaScript run, and renewed source holder were live. No installed launcher, cache mount, replica or running build was changed.
