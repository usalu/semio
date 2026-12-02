import { describe, it, expect, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";
import DashboardPage from "../../📊️dashboard/🟦️.tsx";
import cases from "../🧫️fixtures/🌐️landing/🔣️.json";

const request = vi.hoisted(() => ({ language: "" }));
vi.mock("next/headers", () => ({ headers: async () => new Headers({ "accept-language": request.language }) }));

describe("coordinator landing", () => {
  for (const row of cases) it(row.header, async () => {
    request.language = row.header;
    const markup = renderToStaticMarkup(await DashboardPage({ searchParams: Promise.resolve({}) }));
    const document = new JSDOM(markup).window.document;
    expect(document.querySelector("main")?.getAttribute("lang")).toBe(row.locale);
    expect(document.querySelectorAll('a[href="/api/v1/health"]').length).toBe(row.locale ? 1 : 0);
    expect(document.querySelectorAll("nav a").length).toBe(row.locale ? 1 : 2);
  });
});
