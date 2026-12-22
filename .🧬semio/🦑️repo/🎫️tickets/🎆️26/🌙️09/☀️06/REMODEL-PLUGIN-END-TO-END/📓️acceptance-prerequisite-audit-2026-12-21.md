# Acceptance Prerequisite Audit

The registered graph target is `repo run @semio-tech/remodel-js:browser-acceptance -- ...`. Its script receives the Original invocation through `receiveScriptProcessInvocation`; launch through the graph. Required paired arguments are `--hub URL --serve URL --out PATH --locale en|de --kinds KIND`. Optional `--journey` must be `edit`, and `--serve-b`, if supplied, must equal `--serve`. Output must lie below `🗑️generated`, with 100 characters of headroom under 256. The host beacon must begin `ready:`.

The first authored checks cover editor identity, locales and modes, then all three examples including the 36-frame synthetic orbit. Subsequent import checks use three authored orbit PNGs, a JFIF JPEG, a truncated PNG, and a 45-frame AVI.

Current browser availability, actual service readiness and timing remain unverified. No browser, service or build was started by this audit. The later live baseline reported by the parent supersedes older disposer findings.

## Admission diagnosis

`repo show project @semio-tech/framework-os-dev --json --graph-policy=current` exited 1: `graph: the native read of the sealed generation was refused (Admission); this query has no other reader and stops without an answer. Retry when the host is calm, or seal a generation with repo graph --graph-policy=fresh`. This diagnostic did not set the shared `SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state`; it does not establish shared-state admission.

## Existing publication route

The authored `--serve-existing` React path selects a published catalog, checks the plugin and playground projections, `📣️publication.json` and `🦀️catalog.json`, runs activation freshness and publishes the activation receipt, then calls `ServeScript.runExisting`. Existing-only requires the activation and host receipt and disables Vite artifact producers. It seeds the private instance with retained font, staged modules and activated extensions; TCP readiness has a 600-second deadline and publishes the typed serve lease as `serving`. Grant retention and a smaller safe capacity were not established.
