import { expect, test } from "bun:test";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import cases from "./sourcing-site-capabilities-dec29.json" with { type: "json" };
import declaration from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/🌐️site/🔣️.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import * as boot from "../../../../../../../🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts";
import { siteShellEnvironmentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🐚️shell-environment/🟦️.ts";
import { siteStorageDefinesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts";

const schemaCheck = new Ajv({ strict: false }).compile(schema);

for (const row of cases) test(row.name, async () => {
  const site = row.site === "sourcing" ? declaration : undefined;
  if (site) expect(schemaCheck(site)).toBe(true);
  const environment = siteShellEnvironmentV1(site, { SEMIO_STATIC_SITE: "1" });
  const result = siteStorageDefinesV1("build", undefined, environment);
  expect(result["import.meta.env.VITE_S_BROWSER_STORE"] === '"1"').toBe(row.browserStore);
  const dom = new JSDOM('<main id="root"></main>', { url: "https://sourcing.example/", runScripts: "outside-only" });
  try {
    const { window } = dom;
    Object.defineProperties(window.WebAssembly, {
      Suspending: { configurable: true, value: row.jspi ? function Suspending() {} : undefined },
      promising: { configurable: true, value: row.jspi ? function promising() {} : undefined },
    });
    Object.defineProperty(window, "Worker", { value: function Worker() {} });
    Object.defineProperty(window, "DecompressionStream", { value: function DecompressionStream() {} });
    Object.defineProperty(window.crypto, "subtle", { value: {} });
    window.HTMLCanvasElement.prototype.getContext = (() => row.webgl2 ? {} : null) as typeof window.HTMLCanvasElement.prototype.getContext;
    const requirements = boot.siteBootRequirementsV1(environment);
    if (site) expect(boot.siteBootRequirementsV1({}, site)).toEqual(requirements);
    window.eval(boot.bootProgressScript(requirements, boot.BOOT_READY_SHELL, "[]"));
    const overlay = window.document.querySelector("#semio-boot");
    expect(overlay?.getAttribute("role")).toBe(row.unsupported ? "alert" : "status");
    expect(window.document.documentElement.hasAttribute("data-semio-browser-support")).toBe(row.unsupported);
    if (!row.unsupported) {
      window.document.querySelector("#root")!.innerHTML = '<div data-ui-node-id="first-row"></div>';
      await new Promise<void>(resolve => setTimeout(resolve, 0));
      expect(Boolean(window.document.querySelector("#semio-boot"))).toBe(false);
    }
  } finally { dom.window.close(); }
});
