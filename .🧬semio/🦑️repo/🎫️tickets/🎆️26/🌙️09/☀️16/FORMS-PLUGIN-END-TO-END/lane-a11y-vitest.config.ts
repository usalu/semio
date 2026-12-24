/** 🧪️ Runs the named ui element suites of the a11y lane in jsdom, outside the build queue. */
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
export default { root, cacheDir: resolve(ticket, "🗑️generated/vitest"), test: { server: { deps: { external: [/\/🦑️repo\/🔨️modules\/📚️library\//] } }, environment: "jsdom", globals: true, setupFiles: [resolve(ticket, "lane-a11y-setup.ts")], include: ["🧰️framework/🔨️modules/🖱️ui/**/*.test.{ts,tsx}", "🧰️framework/🔨️modules/🖱️ui/**/🧪️tests/**/🟦️.{ts,tsx}", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/**/*.test.{ts,tsx}"], maxWorkers: 1, fileParallelism: false } };
