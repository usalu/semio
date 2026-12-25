/** 🚪️ The loading card goes once the shell can be used or its boot failed, checked in a jsdom page. */
import { JSDOM } from "jsdom";
import { describe, expect, it } from "vitest";
import { BOOT_PROGRESS_LANGUAGES, BOOT_READY_SHELL, bootLanguages, bootProgressRuntime, bootProgressTotals, missingBootRequirements } from "../../🟦️.ts";

const settled = () => new Promise<void>((done) => setTimeout(done, 0));
const boot = async (markup: string) => {
  const { window } = new JSDOM(`<body><div id="root"></div></body>`, { url: "https://host/" });
  const scope = Object.assign(window, { PerformanceObserver: class { observe() {} disconnect() {} }, BroadcastChannel: undefined });
  bootProgressRuntime({ files: [], requirements: [], ready: BOOT_READY_SHELL, channel: "test", languages: BOOT_PROGRESS_LANGUAGES }, scope, bootLanguages, bootProgressTotals, missingBootRequirements);
  window.document.getElementById("root")!.innerHTML = markup;
  await settled();
  return window.document.getElementById("semio-boot");
};

describe("boot card", () => {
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

  it.each([
    ["the empty shell chrome", `<div></div>`],
    ["a running document restore", `<section role="status" data-semio-bootstrap-status="d">x</section>`],
  ])("stays for %s", async (_name, markup) => {
    expect(await boot(markup)).not.toBeNull();
  });
});
