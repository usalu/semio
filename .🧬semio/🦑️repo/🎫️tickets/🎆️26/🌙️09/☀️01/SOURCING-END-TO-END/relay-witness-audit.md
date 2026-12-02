# Relay Witness Audit

## Local fallback

The targeted pre middleware answers 404 for the sourcing module route and children. `createDevPluginSource.acquireModule` probes the bridge using `requireServedPluginModule`; its unavailable refusal is caught by `multiplexPluginSources`, which then tries the Hub source. Thus the checked HEAD route is on the normal acquisition path, but HEAD alone does not prove which module actually executed. Other local modules remain available.

## Browser witness

The current witness arms before navigation but awaits the exact service-worker bridge response immediately after the home screen and before sign-in or sourcing document creation. React module installation first fetches the descriptor and registers the bridge URL; execution can occur later in a shard worker upon actor creation. Consequently this early wait may expire before the flow triggers it. A page-scoped response observer also requires confirmation that worker-initiated network events are visible in this Playwright configuration. Arm the observer before navigation, await only after each seat actually opens the sourcing document, and use context/worker-aware observation tied to the actual execution request. Do not substitute an independent synthetic fetch as proof of execution. A generation change between the pre-run index read and acquisition must remain a failure or be explicitly revalidated.

## Streaming

Vite config passes `/_semio/hub` to its standard proxy with path rewrite and no self-handled response or body buffering in the configuration. The collaboration link relay pipes both TCP directions. Source inspection therefore reveals no additional full-response buffering at either relay layer, though no actual large transfer was measured. The Hub source separately downloads and verifies bundle files into its browser store, which is not evidence that the relay itself buffers.
