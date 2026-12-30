import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
const source=readFileSync(new URL("./🧪️remodel-live-journey/📜️tools-steps.mjs",import.meta.url),"utf8");
test("dismiss polling bounds locator resolution after the button is removed",()=>{const body=source.slice(source.indexOf("const dismissRun ="),source.indexOf("const finishEdit ="));expect(body).toContain('dismiss.isEnabled({ timeout: 500 })');expect(body).toContain('dismiss.getAttribute("aria-busy", { timeout: 500 })');});
