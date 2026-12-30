import { defineConfig } from "vitest/config";

export default defineConfig({ test: { root: process.cwd(), environment: "node", include: ["🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export/🧊️glb/🧪️tests/*/🟦️.ts"], exclude: ["**/🧰️support/**", "**/node_modules/**"] } });
