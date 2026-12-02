import { defineConfig } from "vitest/config";
import { fileURLToPath } from "node:url";
export default defineConfig({ root: fileURLToPath(new URL(".", import.meta.url)), cacheDir: "./🗑️generated/cad-cache", esbuild: { jsx: "automatic" }, test: { include: ["cad-aside.test.ts", "coordinator.test.tsx"] } });
