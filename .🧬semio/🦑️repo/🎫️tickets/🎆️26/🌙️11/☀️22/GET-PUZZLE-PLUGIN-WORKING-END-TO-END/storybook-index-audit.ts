import { resolve } from "node:path";
import os from "node:os";
import { storyId } from "../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🧪️tests/📚️storybook-index/🟦️.ts";

process.env.STORYBOOK_SCOPE = "puzzle,infinite";
process.env.SEMIO_BUILD_MODE = "prototype";
os.networkInterfaces = () => ({});
process.stdout.write("Loading Storybook core\n");
const { StoryIndexGenerator } = await import("storybook/internal/core-server");
const { normalizeStories } = await import("storybook/internal/common");
const { csfIndexer } = await import("../../../../../../../node_modules/storybook/dist/core-server/presets/common-preset.js");
process.stdout.write("Building index for canonical Puzzle scope glob\n");
const workingDir = process.cwd(), configDir = resolve(".storybook");
const globs = ["../✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/**/🧪️.story.tsx"];
const generator = new StoryIndexGenerator(normalizeStories(globs, { workingDir, configDir }), { workingDir, configDir, indexers: [csfIndexer], docs: {} });
await generator.initialize();
const index = await generator.getIndex();
const coordinates = [
  ["🧩️puzzle🩻️2d", "Overview Select"],
  ["🧩️puzzle🩻️2d", "Lasso Select"],
  ["🧩️puzzle🩻️2d", "Brush Utility"],
  ["🧩️puzzle🩻️2d", "Forced Lod Pane"],
  ["🧩️puzzle🩻️2d/Fixtures", "Nakagin Capsule Tower"],
  ["🧩️puzzle🩻️2d/Fixtures", "Concrete Forest"],
  ["🧩️puzzle🧊️3d", "Nakagin Capsule Tower"],
  ["🧩️puzzle🧊️3d", "Concrete Forest"],
  ["🧩️puzzle🕐️5d", "Nakagin Capsule Tower"],
] as const;
for (const [title, name] of coordinates) process.stdout.write(`${title} / ${name}: ${storyId(index.entries, title, name)}\n`);
process.stdout.write(`Indexed ${Object.keys(index.entries).length} entries\n`);
