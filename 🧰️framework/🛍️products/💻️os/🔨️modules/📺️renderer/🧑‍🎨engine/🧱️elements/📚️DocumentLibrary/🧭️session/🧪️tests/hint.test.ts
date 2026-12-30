import { describe, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { readFileSync } from "node:fs";
import { Script } from "node:vm";
import cases from "./hint.json";
import recovery from "./recovery-intent.json";
import { BROWSER_LAST_DOCUMENT_KEY_V1, readLastDocumentV1, writeLastDocumentV1, chooseStartupDocumentV1, recoveryIntentAvailableV1, rememberRecoveryIntentV1, takeRecoveryIntentV1 } from "../🟦️.ts";

describe("last document hint", () => {
  test("consumes recovery only in its own tab before shared recent drawings", () => {
    const first = new JSDOM("", { url: "https://example.test" }), second = new JSDOM("", { url: "https://example.test" });
    const local = () => first.window.localStorage, a = () => first.window.sessionStorage, b = () => second.window.sessionStorage;
    expect(rememberRecoveryIntentV1(a, recovery.recover)).toBe(true);
    expect(writeLastDocumentV1(local, recovery.other, b)).toBe(true);
    const documents = [{ id: recovery.recover, schema: "draw", changedAt: 1 }, { id: recovery.other, schema: "draw", changedAt: 2 }] as never;
    expect(takeRecoveryIntentV1(b)).toBeNull();
    const startup = () => chooseStartupDocumentV1(documents, takeRecoveryIntentV1(a) ?? readLastDocumentV1(local, a), "draw")?.id;
    expect(startup()).toBe(recovery.recover);
    expect(startup()).toBe(recovery.other);
    first.window.close(); second.window.close();
  });
  test("a failed older recovery cannot consume the newer target", () => {
    const { window } = new JSDOM("", { url: "https://example.test" }), session = () => window.sessionStorage;
    expect(rememberRecoveryIntentV1(session, recovery.recover)).toBe(true);
    expect(recoveryIntentAvailableV1(session)).toBe(true);
    expect(takeRecoveryIntentV1(session)).toBe(recovery.recover);
    expect(rememberRecoveryIntentV1(session, recovery.recover)).toBe(true);
    expect(rememberRecoveryIntentV1(session, recovery.other)).toBe(true);
    expect(takeRecoveryIntentV1(session, recovery.recover)).toBeNull();
    expect(takeRecoveryIntentV1(session)).toBe(recovery.other);
    window.close();
  });
  test("boot memory storage keeps ordinary hints but cannot authorize a recovery reload", () => {
    const source = readFileSync(new URL("../../../../../../🧑‍💻dev/🚚️distribution/🚀️boot/🟨️.js", import.meta.url), "utf8");
    const boot = source.slice(source.indexOf("const remember ="), source.indexOf("const controlled ="));
    const { window } = new JSDOM("", { url: "https://example.test" });
    Object.defineProperty(window, "sessionStorage", { configurable: true, get: () => { throw new Error("security"); } });
    try {
      new Script(boot + "\nremember();").runInNewContext({ window, Symbol });
      const local = () => window.localStorage, session = () => window.sessionStorage;
      expect(writeLastDocumentV1(local, recovery.other, session)).toBe(true);
      expect(readLastDocumentV1(local, session)).toBe(recovery.other);
      expect(recoveryIntentAvailableV1(session)).toBe(false);
      expect(rememberRecoveryIntentV1(session, recovery.recover)).toBe(false);
      expect(takeRecoveryIntentV1(session)).toBeNull();
    } finally { window.close(); }
  });
  test("refuses recovery reload if tab storage cannot retain and consume its intent", () => {
    const inaccessible = () => { throw new Error("security"); };
    const noRemove = () => ({ getItem: () => null, setItem: () => {}, removeItem: () => { throw new Error("security"); } });
    const noWrite = () => ({ getItem: () => null, setItem: () => { throw new Error("quota"); }, removeItem: () => {} });
    for (const storage of [inaccessible, noRemove, noWrite, () => undefined]) {
      expect(recoveryIntentAvailableV1(storage)).toBe(false);
      expect(rememberRecoveryIntentV1(storage, recovery.recover)).toBe(false);
      expect(takeRecoveryIntentV1(storage)).toBeNull();
    }
  });
  test("persists the same values as browser storage", () => {
    const { window } = new JSDOM("", { url: "https://example.test" });
    const storage = () => window.localStorage;
    for (const { id } of cases) {
      expect(writeLastDocumentV1(storage, id)).toBe(true);
      expect(readLastDocumentV1(storage)).toBe(window.localStorage.getItem(BROWSER_LAST_DOCUMENT_KEY_V1));
      expect(readLastDocumentV1(storage)).toBe(id);
    }
    window.close();
  });
  test("uses a tab hint when local storage refuses and clears it after a successful write", () => {
    const { window } = new JSDOM("", { url: "https://example.test" });
    const local = () => window.localStorage, session = () => window.sessionStorage;
    local().setItem(BROWSER_LAST_DOCUMENT_KEY_V1, "old");
    const blocked = () => { throw new Error("security"); };
    expect(writeLastDocumentV1(blocked, "recovered", session)).toBe(true);
    expect(readLastDocumentV1(local, session)).toBe("recovered");
    expect(writeLastDocumentV1(local, "new", session)).toBe(true);
    expect(session().getItem(BROWSER_LAST_DOCUMENT_KEY_V1)).toBeNull();
    expect(readLastDocumentV1(local, session)).toBe("new");
    window.close();
  });
  test("does not claim reload safety when a stale tab hint cannot be replaced", () => {
    const { window } = new JSDOM("", { url: "https://example.test" });
    const local = () => window.localStorage;
    const session = () => ({ getItem: () => "old", setItem: () => { throw new Error("quota"); }, removeItem: () => { throw new Error("security"); } });
    expect(writeLastDocumentV1(local, "new", session)).toBe(false);
    expect(readLastDocumentV1(local, session)).toBe("old");
    window.close();
  });
  test("treats inaccessible storage and failing operations as an absent hint", () => {
    const unavailable = () => { throw new Error("security"); };
    const failing = () => ({ getItem: () => { throw new Error("security"); }, setItem: () => { throw new Error("quota"); }, removeItem: () => { throw new Error("security"); } });
    for (const storage of [unavailable, failing, () => undefined]) {
      expect(readLastDocumentV1(storage)).toBeNull();
      expect(writeLastDocumentV1(storage, "drawing")).toBe(false);
    }
  });
});
