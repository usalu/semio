import { describe, expect, it } from "vitest";
import { SemioFaultError } from "@semio-tech/framework";
import { OPEN_SECRET_REFUSED_MARKER_V1, isOpenSecretRefusalV1, withOpenSecretV1 } from "../../🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { OPEN_SECRET_PROMPT_LABELS_V1, openNaturalFileWithSecretV1, openSecretPromptTextV1 } from "../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { OpenSecretPromptHostV1 } from "../../🧱️elements/🏛️ShellHost/🔑️secret-prompt/🟦️.tsx";

const refusal = (): Error => new Error(`importAppMedia failed: ${OPEN_SECRET_REFUSED_MARKER_V1}`);
const ascii = (text: string): number[] => [...new TextEncoder().encode(text)];

describe("withOpenSecretV1 envelope", () => {
  it("lays out magic, NUL, u16 big-endian length, secret and file bytes exactly", () => {
    const out = withOpenSecretV1("pw", Uint8Array.of(9, 8, 7));
    expect([...out]).toEqual([...ascii("%SEMIO-OPEN-SECRET-1"), 0, 0, 2, 0x70, 0x77, 9, 8, 7]);
    expect(out.length).toBe(21 + 2 + 2 + 3);
  });

  it("measures the secret in UTF-8 bytes and keeps an empty file", () => {
    const out = withOpenSecretV1("äö€", new Uint8Array());
    expect([...out.slice(21, 23)]).toEqual([0, 7]);
    expect(new TextDecoder().decode(out.slice(23))).toBe("äö€");
  });

  it("encodes lengths above 255 big-endian and refuses more than 1024 bytes", () => {
    expect([...withOpenSecretV1("a".repeat(300), new Uint8Array()).slice(21, 23)]).toEqual([1, 44]);
    expect(withOpenSecretV1("a".repeat(1024), new Uint8Array()).length).toBe(23 + 1024);
    expect(() => withOpenSecretV1("a".repeat(1025), new Uint8Array())).toThrow("natural-file.secret-too-long");
    expect(() => withOpenSecretV1("€".repeat(342), new Uint8Array())).toThrow("natural-file.secret-too-long");
  });
});

describe("isOpenSecretRefusalV1", () => {
  it("detects the marker in an Error message or its typed fault bytes", () => {
    expect(isOpenSecretRefusalV1(refusal())).toBe(true);
    expect(isOpenSecretRefusalV1(new SemioFaultError({origin:"plugin",code:"media.payload",severity:"error",message:OPEN_SECRET_REFUSED_MARKER_V1,scope:{},retryable:false}))).toBe(true);
    expect(isOpenSecretRefusalV1(Object.assign(new Error("natural-source.refused"), { fault: new TextEncoder().encode(OPEN_SECRET_REFUSED_MARKER_V1) }))).toBe(true);
    expect(isOpenSecretRefusalV1(new Error("importAppMedia failed: other"))).toBe(false);
    expect(isOpenSecretRefusalV1(OPEN_SECRET_REFUSED_MARKER_V1)).toBe(false);
    expect(isOpenSecretRefusalV1(null)).toBe(false);
  });
});

function harness(secrets: readonly (string | null)[], failure: (secret: string | null) => Error | null) {
  const controller = new AbortController();
  const events: string[] = [];
  const requests: { name: string; attempt: number }[] = [];
  let created = 0;
  const queue = [...secrets];
  const run = openNaturalFileWithSecretV1({
    name: "locked.pdf",
    signal: controller.signal,
    create: async () => { created += 1; events.push(`create ${created}`); return created; },
    importBytes: async (id, secret) => {
      events.push(`import ${id} ${secret}`);
      const error = failure(secret);
      if (error !== null) throw error;
    },
    retire: async (id) => { events.push(`retire ${id}`); },
    requestSecret: async (request) => { requests.push({ name: request.name, attempt: request.attempt }); return queue.shift() ?? null; },
    cancel: () => { events.push("cancel"); controller.abort(new DOMException("cancelled", "AbortError")); },
  });
  return { run, events, requests, controller };
}

describe("openNaturalFileWithSecretV1", () => {
  it("opens an unprotected file without asking", async () => {
    const h = harness([], () => null);
    await expect(h.run).resolves.toBe(1);
    expect(h.requests).toEqual([]);
    expect(h.events).toEqual(["create 1", "import 1 null"]);
  });

  it("asks at attempt 0 after a refusal, then opens with the secret on a fresh instance", async () => {
    const h = harness(["right"], (secret) => (secret === "right" ? null : refusal()));
    await expect(h.run).resolves.toBe(2);
    expect(h.requests).toEqual([{ name: "locked.pdf", attempt: 0 }]);
    expect(h.events).toEqual(["create 1", "import 1 null", "retire 1", "create 2", "import 2 right"]);
  });

  it("asks again with attempt 1 after a wrong secret and cancels on null, retiring every instance", async () => {
    const h = harness(["wrong", null], () => refusal());
    await expect(h.run).rejects.toMatchObject({ name: "AbortError" });
    expect(h.requests).toEqual([{ name: "locked.pdf", attempt: 0 }, { name: "locked.pdf", attempt: 1 }]);
    expect(h.events).toEqual(["create 1", "import 1 null", "retire 1", "create 2", "import 2 wrong", "retire 2", "cancel"]);
    expect(h.controller.signal.aborted).toBe(true);
  });

  it("leaves non-refusal failures untouched and never asks", async () => {
    const failure = new Error("importAppMedia failed: corrupt");
    const h = harness(["x"], () => failure);
    await expect(h.run).rejects.toBe(failure);
    expect(h.requests).toEqual([]);
    expect(h.events).toEqual(["create 1", "import 1 null", "retire 1"]);
  });

  it("does not retry when retiring the refused instance failed", async () => {
    const controller = new AbortController();
    const asked: number[] = [];
    await expect(openNaturalFileWithSecretV1({
      name: "a.pdf", signal: controller.signal, create: async () => 1, importBytes: async () => { throw refusal(); },
      retire: async () => { throw new Error("retire failed"); }, requestSecret: async ({ attempt }) => { asked.push(attempt); return "x"; }, cancel: () => controller.abort(),
    })).rejects.toBeInstanceOf(AggregateError);
    expect(asked).toEqual([]);
  });
});

describe("OpenSecretPromptHostV1", () => {
  it("settles with the submitted secret and publishes the view", async () => {
    const host = new OpenSecretPromptHostV1();
    let notified = 0;
    host.subscribe(() => { notified += 1; });
    const pending = host.request({ name: "a.pdf", attempt: 0, signal: new AbortController().signal });
    const view = host.snapshot();
    expect(view).toMatchObject({ name: "a.pdf", attempt: 0 });
    host.submit(view!.id, "pw");
    await expect(pending).resolves.toBe("pw");
    expect(host.snapshot()).toBeNull();
    expect(notified).toBe(2);
  });

  it("settles null on cancel, ignores a stale id, and closes when the task aborts", async () => {
    const host = new OpenSecretPromptHostV1();
    const first = host.request({ name: "a.pdf", attempt: 0, signal: new AbortController().signal });
    const id = host.snapshot()!.id;
    host.cancel(id + 99);
    expect(host.snapshot()).not.toBeNull();
    host.cancel(id);
    await expect(first).resolves.toBeNull();
    const controller = new AbortController();
    const second = host.request({ name: "b.pdf", attempt: 1, signal: controller.signal });
    expect(host.snapshot()).toMatchObject({ name: "b.pdf", attempt: 1 });
    controller.abort();
    await expect(second).resolves.toBeNull();
    expect(host.snapshot()).toBeNull();
  });

  it("settles a superseded prompt with null and resolves an already aborted request without opening", async () => {
    const host = new OpenSecretPromptHostV1();
    const first = host.request({ name: "a.pdf", attempt: 0, signal: new AbortController().signal });
    const second = host.request({ name: "b.pdf", attempt: 0, signal: new AbortController().signal });
    await expect(first).resolves.toBeNull();
    host.dispose();
    await expect(second).resolves.toBeNull();
    const aborted = new AbortController();
    aborted.abort();
    await expect(host.request({ name: "c.pdf", attempt: 0, signal: aborted.signal })).resolves.toBeNull();
    expect(host.snapshot()).toBeNull();
  });
});

describe("secret prompt labels", () => {
  it("words every part in en and de, names the file, and shows every language for an unknown locale", () => {
    expect(openSecretPromptTextV1("title", "a.pdf", "en-US")).toBe("Password required");
    expect(openSecretPromptTextV1("body", "a.pdf", "de")).toBe("„a.pdf“ ist geschützt. Gib das Passwort ein, um die Datei zu öffnen.");
    expect(openSecretPromptTextV1("wrong", "a.pdf", "de")).toBe("Das Passwort ist falsch. Bitte erneut versuchen.");
    expect(openSecretPromptTextV1("submit", "a.pdf", "fr")).toBe("Open | Öffnen");
    for (const label of Object.values(OPEN_SECRET_PROMPT_LABELS_V1)) expect(label.en.length * label.de.length).toBeGreaterThan(0);
  });
});
