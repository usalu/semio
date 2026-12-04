# Devcontainer Verification

## Contract laws

The checked-in Docker context runner `testDevcontainerContext` passed on Windows through `repo tools exec --light bun`, including its YAML/minimatch oracle. A preliminary `bun test` invocation reported zero tests because this module exports a runner; it is not counted as a pass.

The checked-in `testDevcontainerLifecycle` runner first failed with `EFTYPE` at its background-child check on Windows: its test directly spawned a POSIX `.sh` file. The test fixture now runs a bounded child using `process.execPath` and JavaScript, preserving its actual background-spawn and process-termination assertions across platforms. The same runner then exited zero, including its jsdom, lodash, and SQLite checks and both reported PASS lines. All scratch files were under this ticket's `🗑️generated` directory. No production lifecycle behavior was changed.

## Docker host and capacity

The coordinator's single `docker info` attempt exited 1 because `//./pipe/dockerDesktopLinuxEngine` did not exist; no daemon root or engine capacity was returned. Windows WSL registration identifies `docker-desktop` at `C:\Users\Ueli\AppData\Local\Docker\wsl\main\ext4.vhdx` (100,663,296 bytes), and the existing Docker disk file is `C:\Users\Ueli\AppData\Local\Docker\wsl\disk\docker_data.vhdx` (26,926,383,104 bytes logical file length). Docker Desktop settings show `AutoStart: false` and no custom data location. This does not independently establish the live engine's `DockerRootDir` or filesystem free space inside its VHD.

At measurement, host `statfs` returned C: 5,075,255,296 bytes available and G: 360,020,787,200 bytes available. The configured devcontainer requires substantially more storage than the observed C: headroom. Docker was not started and no image or container was launched, preserving the concurrent build owners. The auxiliary Docker CLI help attempt waited for machine capacity and was canceled.

[Docker's documented Desktop CLI](https://docs.docker.com/reference/cli/docker/desktop/start/) supports `docker desktop start`, with timeout and detached options; this local installation's command availability and zero-touch start have not been verified. A later real run requires sufficient capacity on the actual Docker backing volume and then a fresh `docker info` measurement; the current result is not a container lifecycle verification.

## 3 December Docker endpoint recheck

The enrolled Docker CLI eventually received a reduced capacity grant and ran `docker desktop status`. It returned exit 1 and reported that it could not retrieve a running Desktop status. The actual container remains unverified. At the nearby fleet sample ten grants were active, with 9,211 MB available memory and 11,877 MB of over-reserved grants.
