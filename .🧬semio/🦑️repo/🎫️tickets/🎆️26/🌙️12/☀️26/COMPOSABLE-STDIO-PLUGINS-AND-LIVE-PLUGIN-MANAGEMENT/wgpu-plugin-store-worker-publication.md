# WGPU plugin-store worker publication

The WGPU browser host now registers the real plugin-store service worker at the schema-declared, same-origin root path `/👷️plugin-store-worker.js/🟨️.js`. Its independent browser entry imports the existing registry worker, and the closed package projection emits it alongside the frame worker through `@semio-tech/framework-renderer-wgpu:generate-frame-worker`. The WGPU Vite server mounts the resulting output directory and gives only the exact service-worker script request `Service-Worker-Allowed: /`.

The package projection parser accepts the fourth, schema-owned entry, and the managed target declares its output. The host resolves the absolute route against `location.origin`, so its URL does not depend on whether the host was reached through the generated boot asset or Vite's direct `/@fs/` module path.

`repo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/COMPOSABLE-STDIO-PLUGINS-AND-LIVE-PLUGIN-MANAGEMENT/wgpu-plugin-store-worker-proof.ts --language=en` passed seven route cases and both browser-entry contexts using the real policy and an independent Ajv fixture check. The coordinator independently rendered the four-entry managed closure and verified the projected worker and header policy in Chrome. This proof does not itself execute a full Play launch or publish generated output.
