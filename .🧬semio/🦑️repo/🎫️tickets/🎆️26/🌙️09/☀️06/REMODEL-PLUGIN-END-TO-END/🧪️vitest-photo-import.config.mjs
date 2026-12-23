import { existsSync } from "node:fs";
import { dirname, resolve } from "node:path";

const pending = { name: "pending-blob-wire", enforce: "pre", resolveId: (source, importer) => (source.endsWith("🫧️blob/🟦️.ts") && importer && !existsSync(resolve(dirname(importer), source)) ? "\0pending-blob-wire" : null), load: (id) => (id === "\0pending-blob-wire" ? "export const BLOB_BYTES_MAXIMUM=1,BLOB_GET_MAXIMUM=1,BLOB_MISSING_REFUSAL_CODE='',BLOB_QUERY_MAXIMUM=1;" : null) };

export default { plugins: [pending], cacheDir: resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/vitest-photo-import"), test: { environment: "jsdom", include: [resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🧪️tests/🟦️.test.ts"), resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🟦️.ts")], maxWorkers: 1, fileParallelism: false } };
