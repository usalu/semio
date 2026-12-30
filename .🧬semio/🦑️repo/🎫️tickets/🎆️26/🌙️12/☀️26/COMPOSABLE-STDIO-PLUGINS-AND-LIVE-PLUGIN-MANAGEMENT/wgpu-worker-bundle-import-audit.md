# WGPU worker bundle import ownership

The two reported bare specifiers are actual package exports, separate from the schema-owned browser bundle allowlist:

- `@semio-tech/plugin-registry/hub-source/store`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/package.json` maps it to `🌎️hub-source/🗄️store/🟦️.ts`. The store uses browser Cache/Response APIs and imports the plugin-module contract, hub-source schema, and deployment schema. Deployment schema imports constants from its parent barrel, which side-effect imports `🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🌐️published-page/🟦️.ts`, which reaches `🖼️assets/🌐️published-page/🟦️.ts` and its tile-proxy dependency. The latter is separately rejected in the captured bundle log.
- `@semio-tech/framework/mcp/channel`: `🧰️framework/📦️packages/🟦️typescript/package.json` maps it to `🤖️mcp/🐚️channel/🟦️.ts`, which explicitly reexports `🧰️framework/🔨️modules/🤖️mcp/🐚️channel/🟦️.ts`. That module imports manifest view-state parsing.

Inspected entrypoints and first-hop source imports contain no `node:` dependency; this is not proof of the complete transitive closure. The logged ownership failure stops traversal, so bind the exact exported entries in the authored browser ownership mechanism, extend owned relative declarations for their actual closure, and rerun the supported proof to expose any later browser-incompatible import. Avoid routing either specifier to a package root with a larger unrelated surface. No production file or build was changed.
