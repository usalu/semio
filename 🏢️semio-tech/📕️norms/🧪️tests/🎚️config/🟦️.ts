/** 🧪️ Tests for semio Norms. */
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const testRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

export default defineConfig({ root: testRoot, test: { root: testRoot, name: "@semio-tech/semio-tech-norms", environment: "node", include: ["./🧪️tests/🟦️.ts"], passWithNoTests: false } });
