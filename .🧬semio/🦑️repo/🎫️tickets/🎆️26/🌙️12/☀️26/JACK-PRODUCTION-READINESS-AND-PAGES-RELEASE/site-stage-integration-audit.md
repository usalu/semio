# Staged local-site integration

`js` and `jo` both stage `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/🟦️.ts`. The `js` copy is based on the earlier live file and omits the `jo` `buildLocalSiteProductsV1` preview producer. A combined candidate must reconcile both edits; otherwise the cold preview producer is lost or the later landing is refused for a changed base. The existing `js` environment tests do not exercise that composition.

The `jt` local catalog imports correspond to current Vite aliases for the captured plugin and playground JSON and the named `PLAYGROUND_SESSION` export. This narrow inspection did not establish a defect in those aliases or prove a complete build. No build was dispatched.
