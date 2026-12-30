/** 🪂️ Vitest config of the rehearsal for a test file no package config lists: the React renderer's aliases, one file (`REHEARSAL_ONLY`), run from a copy's root. */
import base from "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts";

const only = process.env.REHEARSAL_ONLY!;
export default { ...base, root: process.cwd(), test: { ...base.test, root: process.cwd(), dir: process.cwd(), include: [only], includeSource: [], testNamePattern: undefined, environment: only.endsWith(".tsx") ? "jsdom" : "node", coverage: { enabled: false } } };
