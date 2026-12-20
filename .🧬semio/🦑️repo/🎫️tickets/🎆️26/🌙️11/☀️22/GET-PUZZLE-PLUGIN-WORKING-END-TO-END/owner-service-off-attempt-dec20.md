# Owner support route with local service selection

The resident client tests and eligibility fixture name `SEMIO_BUILD_SERVICE=off` and `--service=off` as a local command selection. The registered support target was retried through the normal `repo` launcher with `--exclude-dependencies`, preserving its invocation and storage authority. This switch did not remove the required graph host path in this environment.

- Run `20261220T070633191Z-2-b3ot73` with `SEMIO_BUILD_SERVICE=off` captured source digest `sha256:0bcf57155e7c`, passed preflights and failed with `EROFS` creating `/run/user/1000/semio-repo`.
- Run `20261220T070826045Z-2-doebfx` with writable `XDG_RUNTIME_DIR` and `--snapshot=last` was refused before starting: support does not run on the source snapshot, so reuse is inapplicable.
- Run `20261220T070832678Z-2-mdo8ce` with writable `XDG_RUNTIME_DIR=/tmp/semio-puzzle-runtime.tGLOHB` and `SEMIO_BUILD_SERVICE=off` captured source digest `sha256:f1321f72d645`, passed both preflights, started the graph host and failed to listen at `/tmp/semio-puzzle-runtime.tGLOHB/semio-repo/1000/h-d3597d3dfeed.sock`, exit 1. The preceding independent socket probe established `EPERM` on bind/listen in writable scratch. The owner action did not run.

Logs are kept in `.cache/f/runs/` under the run IDs. No support publication or Puzzle build resulted from these attempts. The real build and browser journeys remain unverified.

## Fleet cache recheck

`repo remote-cache status` on the next continuation reported HTTP 503 for the configured fleet endpoint, stale fleet facts, and no server status. A direct, read-only request to the fleet operation's `/healthz` route failed to connect. The inferred mirror health record by itself did not establish that the fleet can accept a Puzzle operation.
