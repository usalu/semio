import {expect, test} from "bun:test";
import {createServer} from "node:http";
import {EventEmitter} from "node:events";
import {mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {hasDeferredStdioBinaryRequest, observeStdioRequests, stdioCorePaths} from "./stdio-origin-observer.ts";

test("observes only selected release core paths, including encoded worker requests", () => {
  const generated = join(import.meta.dirname, "..", "🗑️generated");
  mkdirSync(generated, {recursive: true});
  const root = mkdtempSync(join(generated, "stdio-observer-"));
  try {
    const tree = "/🔌️plugin-modules.1234567890abcdef/";
    writeFileSync(join(root, "release.json"), JSON.stringify({trees: [tree], large: {}}));
    for (const owner of ["🗄️stdio", "🔢️stdio-binary"]) {
      const folder = join(root, tree.slice(1), owner);
      mkdirSync(folder, {recursive: true});
      writeFileSync(join(folder, "component.core2.wasm.gz.bin"), "small");
      writeFileSync(join(folder, "unrelated.js"), "");
    }
    const selected = stdioCorePaths(root), cores = selected.all;
    expect([...selected.binary]).toEqual([...cores].filter(path => path.includes("/🔢️stdio-binary/")));
    expect(cores.size).toBe(2);
    const server = createServer(), observer = observeStdioRequests(server, cores);
    for (const path of cores) server.emit("request", {url: encodeURI(path) + "?x=1"}, {});
    server.emit("request", {url: "/unrelated/component.core2.wasm.gz.bin"}, {});
    expect(observer.paths).toEqual([...cores]);
    observer.close();
    server.emit("request", {url: [...cores][0]}, {});
    expect(observer.paths).toHaveLength(2);
    rmSync(join(root, tree.slice(1), "🗄️stdio", "component.core2.wasm.gz.bin"));
    expect(() => stdioCorePaths(root)).toThrow("Missing Stdio core");
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("neutral startup request cases", () => {
  const fixture = JSON.parse(readFileSync(join(import.meta.dirname, "..", "stdio-origin-observation", "fixture.json"), "utf8"));
  for (const row of fixture.cases) {
    const server = createServer(), cores = new Set<string>([...row.corePaths.binary, ...row.corePaths.stdio]);
    const observer = observeStdioRequests(server, cores);
    for (const request of row.requests) {
      if (request.seq > row.start && request.seq <= row.bootEnd) server.emit("request", {url: request.path}, {});
    }
    expect(observer.paths.length === 0).toBe(row.startupExpected);
    observer.close();
  }
});

test("uses the observed phase boundary and requires the exact binary core", () => {
  const fixture = JSON.parse(readFileSync(join(import.meta.dirname, "..", "stdio-origin-observation", "fixture.json"), "utf8"));
  for (const row of fixture.cases) {
    if (new Set(row.requests.map(request => request.seq)).size !== row.requests.length || row.start >= row.bootEnd) continue;
    const server = createServer(), binary = new Set<string>(row.corePaths.binary);
    const observer = observeStdioRequests(server, new Set<string>([...binary, ...row.corePaths.stdio]));
    for (const request of row.requests) {
      if (request.seq > row.start && request.seq <= row.bootEnd) server.emit("request", {url: request.path}, {});
    }
    const beforeImport = observer.paths.length;
    for (const request of row.requests) {
      if (request.seq <= row.bootEnd || request.seq > row.importEnd) continue;
      const response = Object.assign(new EventEmitter(), {statusCode: request.status});
      server.emit("request", {url: request.path, method: request.method}, response);
      if (request.complete) response.emit("finish");
    }
    expect(hasDeferredStdioBinaryRequest(row.observer ? observer.completed : undefined, beforeImport, binary)).toBe(row.expected);
    observer.close();
  }
});


test("origin proof requires a completed successful GET", async () => {
  const served = "/plugin/binary.core.wasm.gz.bin";
  const binary = new Set([served]);
  const server = createServer((request, response) => {
    response.statusCode = request.url?.includes("missing") ? 404 : 200;
    response.end(request.method === "HEAD" ? undefined : "fixture");
  });
  const unrelated = createServer((_, response) => response.end("fixture"));
  const observer = observeStdioRequests(server, binary);
  const listen = (target: typeof server) => new Promise<string>(resolve => target.listen(0, "127.0.0.1", () => {
    const address = target.address() as {port: number};
    resolve("http://127.0.0.1:" + address.port);
  }));
  try {
    const [url, another] = await Promise.all([listen(server), listen(unrelated)]);
    await (await fetch(another + served)).text();
    expect(observer.paths).toEqual([]);
    await fetch(url + served, {method: "HEAD"});
    await (await fetch(url + served + "?missing")).text();
    expect(observer.paths).toEqual([served, served]);
    expect(hasDeferredStdioBinaryRequest(observer.completed, 0, binary)).toBe(false);
    expect(await (await fetch(url + served)).text()).toBe("fixture");
    expect(hasDeferredStdioBinaryRequest(observer.completed, 0, binary)).toBe(true);
    expect(hasDeferredStdioBinaryRequest(observer.completed, 1, binary)).toBe(false);
  } finally {
    observer.close();
    server.close();
    unrelated.close();
  }
});
