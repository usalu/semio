import { resolve } from "node:path";
export default { resolve: { alias: [
 { find: "@semio-tech/framework/browser-bundle/action-handoff", replacement: resolve("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/original-media.ts") },
 { find: "@semio-tech/framework/actor/page", replacement: resolve("🧰️framework/🔨️modules/🎭️actor/📃️page/🟦️.ts") },
 { find: "@semio-tech/framework-actor/page", replacement: resolve("🧰️framework/🔨️modules/🎭️actor/📃️page/🟦️.ts") },
 { find: "@semio-tech/framework/actor/shard-client/wire", replacement: resolve("🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📜️wire/🟦️.ts") },
] }, test: { environment: "node", include: [resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/original-media-source.test.ts")], maxWorkers: 1 } };
