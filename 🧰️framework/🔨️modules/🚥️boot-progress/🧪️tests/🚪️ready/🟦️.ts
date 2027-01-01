/** 🚪️ The loading card goes once the shell can be used or its boot failed, checked in a jsdom page. */
import { describe, expect, it } from "bun:test";
import { JSDOM } from "jsdom";
import failures from "./🔣️.json" with { type: "json" };
import handoffs from "./handoffs.json" with { type: "json" };
import texts from "../../🔣️.json" with { type: "json" };
import { BOOT_PROGRESS_LANGUAGES, BOOT_READY_SHELL, bootLanguages, bootProgressRuntime, bootProgressScript, bootProgressTotals, missingBootRequirements } from "../../🟦️.ts";

const settled = () => new Promise<void>((done) => setTimeout(done, 0));
const boot = async (markup: string, beforeReady?: (window: JSDOM["window"]) => void) => {
  const { window } = new JSDOM(`<body><div id="root"></div></body>`, { url: "https://host/" });
  const scope = Object.assign(window, { PerformanceObserver: undefined, BroadcastChannel: undefined });
  bootProgressRuntime({ files: [], requirements: [], ready: BOOT_READY_SHELL, channel: "test", planEvent: texts.planEvent, languages: BOOT_PROGRESS_LANGUAGES }, scope, bootLanguages, bootProgressTotals, missingBootRequirements);
  beforeReady?.(window);
  window.document.getElementById("root")!.innerHTML = markup;
  await settled();
  return window.document.getElementById("semio-boot");
};

describe("boot card", () => {
  it.each(failures)("handles failed $tag $rel without resource timing", async ({ tag, rel, fails }) => {
    const overlay = await boot("", (window) => {
      const asset = window.document.createElement(tag);
      asset.setAttribute("rel", rel);
      window.document.head.append(asset);
      asset.dispatchEvent(new window.Event("error"));
    });
    expect(overlay?.getAttribute("role")).toBe(fails ? "alert" : "status");
    expect(overlay?.querySelectorAll("button")).toHaveLength(fails ? 1 : 0);
  });

  it.each([
    ["a rendered program surface", `<div data-ui-node-id="1"></div>`],
    ["a failed boot", `<p role="alert" data-semio-os-shell-error="" data-semio-window-fault="unknown">x</p>`],
    ["a faulted window", `<div role="alert" data-semio-window-fault="plugin-internal">x</div>`],
    ["a crashed program", `<div role="alert" data-plugin-recovery="p">x</div>`],
    ["an unknown route", `<div role="alert" data-shell-route-not-found="/x">x</div>`],
    ["a failed document restore", `<section role="alert" data-semio-bootstrap-status="d">x</section>`],
  ])("goes away for %s", async (_name, markup) => {
    expect(await boot(markup)).toBeNull();
  });

  it.each(handoffs)("hands off to $name outside the root", async ({ markup }) => {
    const overlay = await boot("<div></div>", (window) => window.document.body.insertAdjacentHTML("beforeend", markup));
    expect(overlay?.style.display).toBe("none");
    expect(overlay?.ownerDocument.querySelector("body > section[data-semio=packed-load]")).not.toBeNull();
    const asset = overlay!.ownerDocument.createElement("script");
    overlay!.ownerDocument.head.append(asset);
    asset.dispatchEvent(new overlay!.ownerDocument.defaultView!.Event("error"));
    expect(overlay?.getAttribute("role")).toBe("alert");
    expect(overlay?.style.display).not.toBe("none");
  });

  it("keeps the previous progress hidden after the packed notice closes until the shell is ready", async () => {
    const overlay = await boot("<div></div>", (window) => window.document.body.insertAdjacentHTML("beforeend", handoffs[0]!.markup));
    const page = overlay!.ownerDocument;
    page.querySelector("body > section[data-semio=packed-load]")!.remove();
    await settled();
    expect(overlay?.style.display).toBe("none");
    page.getElementById("root")!.innerHTML = `<div data-ui-node-id="1"></div>`;
    await settled();
    expect(page.getElementById("semio-boot")).toBeNull();
  });

  it.each([
    ["the empty shell chrome", `<div></div>`],
    ["a running document restore", `<section role="status" data-semio-bootstrap-status="d">x</section>`],
  ])("stays for %s", async (_name, markup) => {
    expect(await boot(markup)).not.toBeNull();
  });
});

it("counts the admitted modules and keeps static chunks in the first-screen total", () => {
  const { window } = new JSDOM("<body><div id=root></div></body>", { url: "https://host/map/", runScripts: "outside-only" });
  try {
    const files = [
      ["assets/entry.js", 1000000],
      ["🔌️plugin-modules/utility/program.core.wasm.gz.bin", 2000000],
      ["🔌️plugin-modules/drawing/program.core.wasm.gz.bin", 4000000],
    ] as const;
    window.eval(bootProgressScript([], BOOT_READY_SHELL, JSON.stringify(files)));
    const overlay = window.document.getElementById("semio-boot");
    expect(overlay?.textContent).toContain("of 7.0 MB");
    window.dispatchEvent(new window.CustomEvent(texts.planEvent, { detail: ["/🔌️plugin-modules/drawing/bridge.js?revision=1"] }));
    expect(overlay?.textContent).toContain("of 5.0 MB");
    window.dispatchEvent(new window.CustomEvent(texts.planEvent, { detail: ["https://unrelated.example/🔌️plugin-modules/utility/bridge.js"] }));
    expect(overlay?.textContent).toContain("of 5.0 MB");
  } finally {
    window.close();
  }
});
