import { defineConfig } from "vitest/config";
export default defineConfig({ root: process.cwd(), test: { environment: "node", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️pending-inputs/🧪️tests/🟦️.ts"], maxWorkers: 1 } });
