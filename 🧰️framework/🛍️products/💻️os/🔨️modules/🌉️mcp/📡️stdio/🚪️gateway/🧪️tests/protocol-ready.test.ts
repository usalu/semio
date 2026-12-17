import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { WARM_MCP_HANDSHAKE_ID, WarmMcpGateway, type WarmMcpFrame, type WarmMcpServerPort } from "../🟦️.ts";
import cases from "./protocol-ready.json" with { type: "json" };

for (const row of cases) test(row.name, () => {
  const calls: WarmMcpFrame[][] = [];
  const children: WarmMcpServerPort[] = [];
  const client: WarmMcpFrame[] = [];
  const ready: number[] = [];
  const gateway = new WarmMcpGateway({
    startServer() {
      const frames: WarmMcpFrame[] = [];
      const port = { send: (frame: WarmMcpFrame) => { frames.push(frame); }, stop() {} };
      calls.push(frames);
      children.push(port);
      return port;
    },
    protocolReady: port => { expect(gateway.role(port)).toBe("current"); ready.push(children.indexOf(port)); },
    toClient: frame => { client.push(frame); },
    log() {},
  });
  const sql = new Database(":memory:");
  try {
    gateway.markUsable();
    if (row.mode === "legacy") {
      gateway.fromClient({ id: 1, method: "initialize", params: {} });
      gateway.fromClient({ method: "notifications/initialized" });
    } else {
      gateway.fromClient({ id: 7, method: "server/discover", params: { scope: "fixture" } });
    }
    expect(children).toHaveLength(1);
    expect(ready).toEqual([]);

    let child = 0;
    let id: WarmMcpFrame["id"] = row.mode === "legacy" ? WARM_MCP_HANDSHAKE_ID : 7;
    if (row.replacement) {
      gateway.fromServer({ id, result: {} }, children[0]);
      gateway.stagingFinished(0, true);
      expect(ready).toEqual([0]);
      expect(children).toHaveLength(2);
      child = 1;
      const discovery = calls[child]!.find(frame => frame.method === "server/discover");
      expect(discovery?.params).toEqual({ scope: "fixture" });
      expect(typeof discovery?.id).toBe("string");
      id = discovery!.id;
    }
    if (row.reply === "closed") gateway.clientClosed();
    if (row.reply === "wrong") id = "unmatched";
    const reply = row.reply === "error" ? { id, error: { code: -32603 } } : row.reply === "request" ? { id, method: "malicious/request", result: {} } : { id, result: {} };
    gateway.fromServer(reply, children[child]);
    gateway.fromServer(reply, children[child]);

    const oracle = sql.query("SELECT CASE WHEN ?1 THEN 1 ELSE 0 END + CASE WHEN ?2 = 'success' THEN 1 ELSE 0 END AS total").get(Number(row.replacement), row.reply) as { total: number };
    expect(ready).toHaveLength(oracle.total);
    expect(ready).toEqual(row.ready);
    if (row.replacement) expect(client.some(frame => frame.id === id)).toBe(false);
  } finally {
    gateway.clientClosed();
    sql.close();
  }
});
