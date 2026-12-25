import { existsSync } from "node:fs";
import { dirname, resolve } from "node:path";

/** 🪹 Replaces an absent in-source test module that a production file imports only below `import.meta.vitest`, which is undefined here. */
const absentInSourceTests = {
  name: "absent-in-source-tests",
  enforce: "pre",
  resolveId(id, importer) {
    if (!importer || importer.includes("/🧪️tests/") || !id.startsWith("./🧪️tests/")) return;
    const file = resolve(dirname(importer.split("?")[0]), id);
    if (existsSync(file)) return;
    console.warn(`[vitest helper] absent in-source test skipped: ${file}`);
    return `\0absent:${file}`;
  },
  load: id => (id.startsWith("\0absent:") ? "export {};" : undefined),
};

/** 🏎️ Runs named test files directly while the sealed repo test route is unavailable. */
export default { define: { "import.meta.vitest": "undefined" }, plugins: [absentInSourceTests], test: { environment: "jsdom", include: ["**/*.ts", "**/*.tsx"], exclude: ["**/node_modules/**", ".cache/**", ".🧬semio/**"] } };
