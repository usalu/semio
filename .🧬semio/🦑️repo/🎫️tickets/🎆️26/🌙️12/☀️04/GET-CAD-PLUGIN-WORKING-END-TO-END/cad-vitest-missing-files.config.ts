/** 🩹️ A CAD vitest configuration with stand-ins for shared files that have not arrived; select the base one with SEMIO_CAD_BASE_CONFIG and, for a suite its include list omits, SEMIO_CAD_ONLY_FILE. */
import { existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const base = (await import(pathToFileURL(resolve(process.cwd(), process.env.SEMIO_CAD_BASE_CONFIG!)).href)).default;

const only = process.env.SEMIO_CAD_ONLY_FILE;

export default {
  ...base,
  ...(only ? { test: { ...base.test, include: [resolve(process.cwd(), only)], includeSource: [] } } : {}),
  plugins: [
    {
      name: "semio-missing-shared-files",
      enforce: "pre" as const,
      resolveId(source: string, importer: string | undefined) {
        if (source === "bun:test") return resolve(here, "cad-vitest-bun-test.ts");
        const from = importer?.split("?")[0];
        if (!from?.includes("/🧰️framework/") || !source.startsWith(".") || existsSync(resolve(dirname(from), source))) return null;
        console.warn(`absent shared module: ${resolve(dirname(from), source)}`);
        return resolve(here, "cad-vitest-absent-module.ts");
      },
    },
    ...(base.plugins ?? []),
  ],
};
