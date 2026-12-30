/** 🧪️ Exercises the held update contract through independent JS DOM and accessible role queries. */
import { expect, mock, test } from "bun:test";
import { getByRole, queryByRole } from "@testing-library/dom";
import Ajv from "ajv";
import { JSDOM, VirtualConsole } from "jsdom";
import { installHeldUpdateNoticeV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const initial = ["held", "active", "installing", "first", "foreign", "unsupported", "refused"];
const steps = ["check", "discover", "installed", "signal", "dismiss", "activated"];
const notices = ["en", "de", "both", "none"];

test("the language-neutral corpus has a closed lifecycle and expected notice vocabulary", () => {
  const schema = { type: "object", additionalProperties: false, required: ["worker", "registration", "en", "de", "cases"], properties: {
    worker: { const: "/semio-update-worker.js" }, registration: { const: { type: "module", scope: "/" } },
    en: { type: "string", minLength: 1 }, de: { type: "string", minLength: 1 },
    cases: { type: "array", items: { type: "object", additionalProperties: false, required: ["name", "languages", "initial", "steps", "notices"], properties: {
      name: { type: "string" }, languages: { type: "array", items: { type: "string" } }, initial: { enum: initial },
      steps: { type: "array", items: { enum: steps } }, notices: { type: "array", items: { enum: notices } },
    } } },
  } };
  expect(new Ajv({ strict: true }).compile(schema)(fixture)).toBe(true);
});

for (const row of fixture.cases) test(row.name, async () => {
  const console = new VirtualConsole(), browserError = mock(() => {});
  console.on("jsdomError", browserError);
  const { window } = new JSDOM('<input aria-label="Drawing name"/>', { url: "https://cad.example/r/test", virtualConsole: console });
  try {
    const { document } = window, app = getByRole(document.body, "textbox");
    app.focus();
    const postMessage = mock(() => {});
    const worker = (state: ServiceWorkerState, path = fixture.worker) => Object.assign(new window.EventTarget(), {
      state, scriptURL: new URL(path, window.location.href).href, postMessage,
    });
    const reg = Object.assign(new window.EventTarget(), {
      active: row.initial === "first" ? null : worker("activated"),
      waiting: row.initial === "held" || row.initial === "foreign" ? worker("installed", row.initial === "foreign" ? "/foreign.js" : undefined) : null,
      installing: row.initial === "installing" || row.initial === "first" ? worker("installing") : null,
    });
    const register = mock(async (_path: string, _options: RegistrationOptions) => {
      if (row.initial === "refused") throw new DOMException("Blocked", "SecurityError");
      return reg;
    });
    const current = reg.active;
    const services = Object.assign(new window.EventTarget(), { register, controller: current });
    await installHeldUpdateNoticeV1(document, { languages: row.languages, language: "fr", serviceWorker: row.initial === "unsupported" ? undefined : services as unknown as ServiceWorkerContainer });
    if (row.initial === "unsupported") expect(register).not.toHaveBeenCalled();
    else {
      expect(register).toHaveBeenCalledTimes(1);
      expect(register).toHaveBeenCalledWith(fixture.worker, fixture.registration);
    }
    const signal = () => reg.dispatchEvent(new window.Event("updatefound"));
    const outcomes: string[] = [];
    for (const step of row.steps) {
      if (step === "discover") { reg.installing = worker("installing"); signal(); }
      if (step === "installed") {
        reg.waiting = reg.installing;
        reg.installing = null;
        reg.waiting!.state = "installed";
        reg.waiting!.dispatchEvent(new window.Event("statechange"));
      }
      if (step === "activated") {
        reg.active = reg.waiting;
        reg.waiting = null;
        services.controller = reg.active;
        services.dispatchEvent(new window.Event("controllerchange"));
      }
      if (step === "signal") signal();
      if (step === "dismiss") {
        const button = getByRole(document.body, "button", { name: /Dismiss|Ausblenden/ });
        button.focus();
        expect(document.activeElement).toBe(button);
        button.click();
      }
      const status = queryByRole(document.body, "status");
      if (status !== null) {
        expect(status.parentElement?.style.overflow).toBe("auto");
        expect(status.parentElement?.querySelector("button")?.style.borderBlockStart).toMatch(/^1px solid/i);
        expect(status.getAttribute("aria-live")).toBe("polite");
        expect(status.getAttribute("aria-atomic")).toBe("true");
        expect(getByRole(document.body, "button", { name: /Dismiss|Ausblenden/ })).toBeDefined();
      }
      const message = status?.textContent;
      outcomes.push(message === undefined ? "none" : message === fixture.en ? "en" : message === fixture.de ? "de" : message === `${fixture.en} / ${fixture.de}` ? "both" : String(message));
      expect(document.activeElement).toBe(app);
    }
    expect(outcomes).toEqual(row.notices);
    expect(postMessage).not.toHaveBeenCalled();
    expect(browserError).not.toHaveBeenCalled();
    expect(window.location.href).toBe("https://cad.example/r/test");
  } finally { window.close(); }
});
