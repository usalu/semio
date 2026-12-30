import {expect, test} from "bun:test";
import {EventEmitter} from "node:events";
import type {Server} from "node:http";
import {observeEnergyRequests} from "./engine-request-observer.ts";

test("origin capture includes a service-worker request absent from page events", () => {
  const server = new EventEmitter(), page = new EventEmitter();
  const captured = observeEnergyRequests(server as Server), pageRequests: string[] = [];
  page.on("request", (url: string) => pageRequests.push(url));
  server.emit("request", {url: "/%F0%9F%94%8B%EF%B8%8Fenergy/engine.core.wasm.gz.bin?release=1"});
  expect(pageRequests).toEqual([]);
  expect(captured.paths).toEqual(["/🔋️energy/engine.core.wasm.gz.bin"]);
  server.emit("request", {url: "/%invalid"});
  server.emit("request", {url: "/other/engine.core.wasm.gz.bin"});
  expect(captured.paths).toHaveLength(1);
  captured.close();
  server.emit("request", {url: "/🔋️energy/another.core.wasm.gz.bin"});
  expect(captured.paths).toHaveLength(1);
});
