# Launcher Probe Audit

The failed pinned run reported `obsolete-generations`, then a launcher guard refusal; it explicitly published nothing. `probeInstalledLauncherV1` runs `repo --version` from the system temporary directory using the child PATH after removing `SEMIO_WORKSPACE_ROOT`. It renders `?` whenever stdout does not match `repo launcher <semver>`, including a bootstrap seed; it is not evidence that a numeric older version was measured.

On this host `/Users/ueli/.local/bin/repo --version` prints launcher 1.1.0, while `/usr/local/bin/repo` and `/Users/ueli/.local/share/semio/launcher/bin/repo` print an unversioned launcher seed. Thus executable selection can account for the refusal, but the failed child's effective PATH and probe result were not captured, so this is not proved. The advertised install script delegates to `🔩️native/🥾️bootstrap/🐚️.sh launcher`.

Next inspect the actual issued child environment and executable resolution, probe both absolute launchers from a temporary working directory without the workspace-root variable, and inspect the exact qualified dependency graph status failure in its own run output. Any dependency generation must be published under the ordinary current ownership and receipt checks; this audit cannot establish that the older held source may overwrite current ownership safely. No installation or dependency mutation was performed.
