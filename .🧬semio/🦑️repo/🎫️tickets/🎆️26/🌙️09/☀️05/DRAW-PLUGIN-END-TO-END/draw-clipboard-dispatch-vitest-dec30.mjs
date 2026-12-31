import chooser from "./clipboard-source-chooser.vitest.mjs";
import funnel from "./clipboard-funnel-choice.vitest.mjs";

export default { test: { environment: "jsdom", include: [
  ...chooser.test.include,
  ...funnel.test.include,
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧪️tests/🟦️.ts",
] } };
