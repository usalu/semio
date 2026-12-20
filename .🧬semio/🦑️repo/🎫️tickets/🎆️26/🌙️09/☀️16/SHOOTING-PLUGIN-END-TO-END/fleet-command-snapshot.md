# Fleet Command Snapshot Dependency

The live repo CLI Cargo manifest refers to semio-framework-repo-cli-fleet-command at the exact fleet-status/command package path. That live Cargo.toml exists, declares the matching package, and its configured Rust source exists. The live CLI entrypoint and repo-cli implementation use that package. Git read-only status reports the package manifest as untracked.

The failing immutable 9c5d4e7e351d snapshot is reported missing that manifest. A stale dependency path is not supported by the live evidence; the build input snapshot or artifact closure must include the newly present owner. No source was changed and no Cargo command was run.

The live Cargo.toml was born at 10:23:09 UTC before the 10:56:05 UTC capture. The actual snapshot receipt and manifest at /Users/ueli/.l/3f08/s/repo-2 identify digest 9c5d4e7e351d, source mode root, generation 61, listing, consistent true, and 353 pending paths; the manifest omits the Cargo.toml and the corresponding package subtree is absent. The file is untracked but not ignored. The cause of the omission is not established.

The supported --source=live run option executes against live sources while the graph still uses a snapshot. SEMIO_SOURCE_SNAPSHOT_FRESH=1 requests a fresh full verification in snapshotAdvanceV1, although snapshotCaptureV1 may use native delta against its prior manifest; it is not evidence that the missing file will be included. --snapshot selects reuse of last or a digest, not a fresh inventory. No new snapshot or build was started.

The later persistent base generation 62 was verified at 11:41:37 UTC. Its manifest now includes the path; its physical Cargo.toml and the live file have identical SHA-256 ee87a5d663cde28e6f3a631c150478d7cae33a9fadd73b87607e5f4757418b02, and the path is absent from the current pending set. A new lane derived from this base should carry this particular file, but its own manifest should be checked. The precise reason generation 61 omitted the earlier live file is unproved.
