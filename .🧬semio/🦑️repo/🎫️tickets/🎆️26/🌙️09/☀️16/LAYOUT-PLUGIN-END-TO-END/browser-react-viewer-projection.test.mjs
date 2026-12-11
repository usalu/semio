/** 🧪 Checks page offset and scale against language-neutral authored cases. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { project } from "./browser-react-viewer-projection.mjs";
for (const c of JSON.parse(readFileSync(new URL("./browser-react-viewer-projection-cases.json", import.meta.url)))) assert.deepEqual(project(c.page, c.world), c.expected);
