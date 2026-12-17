# Export Dry Run Source Authority

Run `20261216T075848689Z-96526-ytv8ie` ran live despite `--source=snapshot`: `snapshotDueV1` explicitly excludes `--dry-run`, and the door permits that combination without capture. Cargo and import checks passed. The resident service then refused an SQLite path in the pinned Play lane because the SQLite leaf is a symbolic link to the live cache. The guard deliberately refuses that leaf.

The generated launchd job for this attempt names the live checkout as working directory and source script, with no lane path in its recorded environment. The exact startup caller that substituted the lane has not been established. No host state was changed.

The declared `release-export` task uses snapshot source, outputs the literal `dist/cdn`, and exports under held published-page custody while checking cohort, manifest and every file digest. After the build succeeds, its canonical command is `repo run @semio-tech/semio-tech-play:release-export --configuration=release --tool=semio --source=snapshot --skip-remote-cache --bail --language=en --output=stream` without `--dry-run`. This route is not yet demonstrated to bypass the service startup defect.
