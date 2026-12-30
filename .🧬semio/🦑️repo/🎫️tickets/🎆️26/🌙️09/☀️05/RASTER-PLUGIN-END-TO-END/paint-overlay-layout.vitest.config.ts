import { defineConfig } from "vitest/config";
export default defineConfig({ test: { environment: "jsdom", include: ["**/⏳️image-loading/🧪️tests/overlay-layout.test.tsx"], exclude: ["**/.cache/**", "**/node_modules/**"] } });
