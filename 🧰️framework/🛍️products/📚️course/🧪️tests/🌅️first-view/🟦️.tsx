/** 🌅️ The static first view a release document stands in front of the client: the client takes it off once its first screen has committed, and not before; it is gone when the client shows the screen it welcomed, a second take-off is a no-op, and a document without one is left alone.
 *
 * @see ../../🎯️targets/⚛️react/🔨️modules/🌅️first-view/🟦️.ts
 * @see ../../../../../🎓️teaching/🏛️architecture/📚️course/🏗️builder/🌐️vite/🌅️first-view/🟦️.ts — the document that carries it */
import { act, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { decodeQueryEnvelope, encodeQueryResult, type HttpResponse, type HttpTransport } from "@semio-tech/framework-server";
import type { CourseView, Query } from "@semio-tech/course";
import { courseInstance, memoryStorageOrigin, mountCourse, type PresenceConnect } from "@semio-tech/course-react";
import { FIRST_VIEW_ELEMENT_ID, releaseFirstView } from "../../🎯️targets/⚛️react/🔨️modules/🌅️first-view/🟦️.ts";

const TENANT = "test-course";
const text = (en: string, de: string) => ({ en, de });
const COURSE: CourseView = { id: TENANT, title: text("Test course", "Testkurs"), introduction: { title: text("Welcome to the test course", "Willkommen im Testkurs"), paragraphs: [text("Quizzes about everyday physics.", "Quizze über Alltagsphysik.")] }, quizzes: [], badges: [] };
const QUIET_PRESENCE: PresenceConnect = () => ({ readyState: 0, onopen: null, onmessage: null, onclose: null, onerror: null, send: () => undefined, close: () => undefined });
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const reply = (status: number, body: unknown): HttpResponse => ({ status, text: async () => JSON.stringify(body), bytes: async () => encoder.encode(JSON.stringify(body)) });
const proctor: HttpTransport = {
  send: async (request) => {
    if (request.method === "GET" && request.path === "/instance") return reply(200, courseInstance());
    const body = JSON.parse(typeof request.body === "string" ? request.body : decoder.decode(request.body)) as unknown;
    const query = JSON.parse(decoder.decode(decodeQueryEnvelope(body).arguments)) as Query;
    return query.type === "course" ? reply(200, encodeQueryResult({ kind: "snapshot", value: encoder.encode(JSON.stringify(COURSE)), frontier: null })) : reply(404, { kind: "notFound", message: query.type });
  },
};
const view = (): HTMLElement => document.body.appendChild(Object.assign(document.createElement("div"), { id: FIRST_VIEW_ELEMENT_ID }));

afterEach(() => {
  document.getElementById(FIRST_VIEW_ELEMENT_ID)?.remove();
  document.documentElement.removeAttribute("lang");
});

describe("🌅️ first view release", () => {
  it("takes the view off the document, once, and leaves a document without one alone", () => {
    view();
    expect(releaseFirstView(document)).toBe(true);
    expect(document.getElementById(FIRST_VIEW_ELEMENT_ID)).toBeNull();
    expect(releaseFirstView(document)).toBe(false);
  });

  it("stands until the client shows its first screen, then goes, and the client never adopts it", async () => {
    const welcome = view();
    welcome.innerHTML = "<p>Willkommen im Testkurs</p>";
    const root = document.body.appendChild(document.createElement("div"));
    let unmount: () => void = () => undefined;
    act(() => {
      unmount = mountCourse(root, { proctor: "", tenant: TENANT, language: "de", presence: QUIET_PRESENCE, transport: () => proctor, storage: memoryStorageOrigin().tab(), languages: [], timing: { minMs: 1, maxMs: 4 } });
    });
    expect(document.getElementById(FIRST_VIEW_ELEMENT_ID)).toBe(welcome);
    expect(root.contains(welcome)).toBe(false);
    await within(root).findByText("Willkommen im Testkurs", { selector: "[data-slot=introduction-info-box-title]" }, { timeout: 20_000 });
    await waitFor(() => expect(document.getElementById(FIRST_VIEW_ELEMENT_ID)).toBeNull(), { timeout: 5_000 });
    expect(welcome.isConnected).toBe(false);
    expect(welcome.innerHTML).toBe("<p>Willkommen im Testkurs</p>");
    act(() => unmount());
    root.remove();
  }, 60_000);
});
