// 📶 Verify the reconnect browser fixture and its actual WebSocket capture behavior.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const root = new URL("./", import.meta.url);
const scenario = JSON.parse(readFileSync(new URL("process-actions-reconnect.json", root)));
const names = scenario.map(step => step.name);
const subscribe = names.findIndex(name => name.includes("folder watch opens"));
const cut = names.findIndex(name => name.includes("adds one step"));
const interrupt = names.findIndex(name => name.includes("close active stream socket"));
const resume = names.findIndex(name => name.includes("watch resumes"));
assert.ok(subscribe >= 0 && interrupt > subscribe && resume > interrupt && cut > resume);
assert.ok(scenario[subscribe].js.includes('channel.open("backbone.folder"'));
assert.ok(scenario[subscribe].js.includes("new mux.StreamMuxChannelV1"));
assert.ok(scenario[subscribe].js.includes("import(window.__reconnectFixture.moduleUrl)"));
assert.ok(scenario[subscribe].js.includes("window.__reconnectFixture.folderUri"));
assert.ok(!JSON.stringify(scenario).includes(process.cwd()));
assert.ok(scenario[interrupt].js.includes("window.__reconnectSockets[window.__reconnect.offset]"));
assert.ok(scenario[resume].js.includes("modes.includes('resumed')"));
assert.ok(scenario[resume].js.includes("links>window.__reconnect.links"));
assert.ok(scenario[cut].js.includes("Number.isFinite(a.vol)"));
assert.ok(scenario[cut].js.includes("a.vol<b.vol*(1-1e-5)"));
const preload = readFileSync(new URL("reconnect-preload.js", root), "utf8");
class Socket {
  static OPEN = 1;
  constructor(url) { this.url = url; this.readyState = 1; this.closed = false; }
  close() { this.closed = true; }
}
const window = {WebSocket: Socket};
const moduleUrl = "/@fs/test-root/stream-mux.ts", folderUri = "folder://C:/scratch/reconnect";
vm.runInNewContext(`(${preload})(moduleUrl, folderUri)`, {window, URL, moduleUrl, folderUri, location: {href: "http://localhost/"}});
assert.equal(window.__reconnectFixture.moduleUrl, moduleUrl);
assert.equal(window.__reconnectFixture.folderUri, folderUri);
const other = new window.WebSocket("ws://localhost/other");
const mux = new window.WebSocket("ws://localhost/semio-stream-mux");
assert.equal(window.__reconnectSockets.length, 1);
window.__reconnectSockets[0].close(1000, "test");
assert.equal(mux.closed, true);
assert.equal(other.closed, false);
