import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🖼️image-owner/🟦️.test.tsx"], environment: "jsdom", maxWorkers: 1, pool: "threads" } });
