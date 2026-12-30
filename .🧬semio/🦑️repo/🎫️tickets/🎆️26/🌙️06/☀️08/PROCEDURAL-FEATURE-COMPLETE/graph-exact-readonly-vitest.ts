import { startVitest } from "vitest/node";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧪️tests/🪟️overlay-placement/🟦️.tsx";
const local = createRequire(resolve(file));
const alias = ["react", "react/jsx-runtime", "react/jsx-dev-runtime", "react-dom", "react-dom/client", "react-dom/test-utils"].map(entry => ({ find: new RegExp("^" + entry + "$"), replacement: local.resolve(entry) }));
alias.push({ find: /^@semio-tech\/ui-react\/runtime$/, replacement: resolve("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎠️runtime/🟦️.ts") });
const test = await startVitest("test", [], {
  config: false, include: [file], maxWorkers: 1, watch: false, environment: "jsdom",
  setupFiles: ["🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts"],
  server: { deps: { inline: ["@semio-tech/ui-react", "@testing-library/react"] } },
}, { resolve: { alias } });
if (!test) process.exitCode = 1;
