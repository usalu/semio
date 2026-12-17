import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ["archive-poll.test.ts"], environment: "node", maxWorkers: 1 } });
