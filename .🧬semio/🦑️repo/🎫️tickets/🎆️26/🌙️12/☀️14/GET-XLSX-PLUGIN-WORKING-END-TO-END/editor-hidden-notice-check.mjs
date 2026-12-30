/** 🧪 Checks stale, wrong-locale and unrelated notice cases. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
import {freshHiddenNotice} from "./editor-hidden-notice.mjs";
const here = dirname(fileURLToPath(import.meta.url));
const cases = JSON.parse(readFileSync(join(here, "editor-hidden-notice-cases.json"), "utf8"));
const fixture = JSON.parse(readFileSync(join(here, "editor-hidden-fixture.json"), "utf8"));
for (const c of cases) assert.equal(freshHiddenNotice(c.events, c.before, c.visible, fixture.locales[c.locale].hidden), c.expected, c.id);
console.log("fresh hidden notice cases: pass");
