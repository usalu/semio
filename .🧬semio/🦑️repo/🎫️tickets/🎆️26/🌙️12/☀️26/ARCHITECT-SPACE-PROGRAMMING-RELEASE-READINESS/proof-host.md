# Proof host outside the regular builder (2026-12-27)

Proof of concept, not a release. App channel 27. Architect sources from capture `e7ff084231ca`. Engines, shard worker, preview2 shim, fonts and renderer assets reused from the `site-trial-release` build of capture `f58975f9e9af`. Regular builder and its receipt check not used and not changed.

## Command (repository root)

```
"<this ticket>/poc-host-scripts/build.sh" architect site architect="$PWD/.cache/b/p/m/browser/prototype/modules/🏛️architect"
```

Output: `<this ticket>/🗑️generated/poc-host/site`. Serve: `python3 -I poc-host-scripts/serve.py <site> 8877`, open `/?example=demo`.

## Clone

A `cp -c` clone of the capture, path in `🗑️generated/poc-host/clone-path` (session scratchpad: source checks refuse paths over 256 characters, which the ticket folder exceeds). Its `.cache` (links back into the capture) was removed. Patches `shell-release` 01-06 and 08-25 applied; 07 (evaluation visibility, flow graphs) does not apply to this capture and was skipped.

Workspace package links point at the live tree; the Vite config takes every such module from the clone and fails on any live module.

## Proven with the Procedural module (`generation2d`)

- Catalog renders from staged descriptors; a channel 25 descriptor is refused.
- Vite build passes (about 10 s); content check: 0 findings (no `/Users/` paths, no private keys, files below 100 MB, static references present).
- In the Browser pane the shell boots, loads plugin and extension modules and the shard worker, and opens the demo; all requests answered except the optional `packed.json`, since added.
- Surface, Editor and NodeGraph engines import and instantiate.
- The gzip copier works on a raw module folder (tried on Flow).

## Not proven

- Anything with the Architect module; Surface and Editor session methods against the capture; document persistence after reload; German UI.
- The build omits the Flow engine, so Procedural's flow graph shows a refusal. Architect's graph window sends no host snapshot and therefore uses the NodeGraph engine.
- No service worker.
