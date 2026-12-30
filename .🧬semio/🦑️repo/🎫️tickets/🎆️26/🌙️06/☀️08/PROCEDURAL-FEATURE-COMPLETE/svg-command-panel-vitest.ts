import { startVitest } from "vitest/node";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️command-panel/🟦️.tsx";
const local = createRequire(resolve(file));
const alias = ["react", "react/jsx-runtime", "react/jsx-dev-runtime", "react-dom", "react-dom/client", "react-dom/test-utils"].map(entry => ({ find: new RegExp("^" + entry + "$"), replacement: local.resolve(entry) }));
const test = await startVitest("test", [], {
  config: false, include: [file, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/svg-command-panel.test.tsx"], maxWorkers: 1, watch: false, environment: "jsdom",
  setupFiles: ["🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts"],
  server: { deps: { inline: ["@semio-tech/ui-react", "@testing-library/react"] } },
}, { resolve: { alias } });
if (!test) process.exitCode = 1;
