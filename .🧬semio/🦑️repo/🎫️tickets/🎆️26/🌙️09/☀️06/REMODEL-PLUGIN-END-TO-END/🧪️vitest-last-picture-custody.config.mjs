import { resolve } from "node:path";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🖼️last-picture";
const output = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated";
export default { cacheDir: resolve(output, "vitest-last-picture-custody"), test: { include: [resolve(root, "*.test.tsx")], environment: "jsdom", maxWorkers: 1, fileParallelism: false } };
