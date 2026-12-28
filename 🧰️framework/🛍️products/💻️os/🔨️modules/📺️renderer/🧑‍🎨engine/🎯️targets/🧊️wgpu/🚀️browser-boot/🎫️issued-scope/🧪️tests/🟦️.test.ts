import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { readIssuedWgpuHubOriginV1, readIssuedWgpuScopeV1 } from "../🟦️.ts";

test("issued metadata requires a unique fixed safe origin", () => {
  const dom = new JSDOM("<meta name=semio-wgpu-plugin-scope content=issued-v1><meta name=semio-wgpu-hub-origin content=http://127.0.0.1:8000>", { url: "http://127.0.0.1:8001" });
  expect(readIssuedWgpuHubOriginV1(dom.window.document, dom.window.location as unknown as Location)).toBe("http://127.0.0.1:8000");
  dom.window.document.querySelector("meta[name=semio-wgpu-hub-origin]")!.setAttribute("content", "http://example.com");
  expect(() => readIssuedWgpuHubOriginV1(dom.window.document, dom.window.location as unknown as Location)).toThrow();
  dom.window.close();
});
test("scope reader bounds and validates server response", async () => {
  const previous = globalThis.fetch;
  try {
    globalThis.fetch = async (url, init) => { expect(url).toBe("/_semio/wgpu/issued-plugin-scope"); expect(init?.redirect).toBe("error"); return Response.json({ revision: "r", pluginIds: ["a"], hubOrigin: "https://hub.example" }); };
    expect((await readIssuedWgpuScopeV1(new AbortController().signal)).pluginIds).toEqual(["a"]);
    globalThis.fetch = async () => new Response("x".repeat(2097153));
    await expect(readIssuedWgpuScopeV1(new AbortController().signal)).rejects.toThrow("too large");
  } finally { globalThis.fetch = previous; }
});
