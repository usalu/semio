import { defineConfig } from "vitest/config";
export default defineConfig({ test: { environment: "jsdom", include: ["**/🪟️Window/🧪️tests/pane-frame-sync.test.ts", "**/🪟️Window/🧪️tests/pane-mutation.test.ts"], exclude: ["**/.cache/**", "**/node_modules/**"] } });
