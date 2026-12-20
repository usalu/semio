# Native Refresh Waits for Replica

At 1797789546780 ms the fresh g1-m18 replica attestation reported `sync: false`, 36,589 incoming and 30,651 checkout entries queued. The readiness implementation interprets a fresh positive checkout queue as replica backlog and defers the native stage while it catches up. The full verifier was still awaiting its daemon response. This supports waiting for the active replica rather than forcing a build from an incomplete tree. Disk free space had fallen to about 31 GiB and requires continued monitoring while the queue drains.
