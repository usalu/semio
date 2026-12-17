import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { WarmMcpGateway, type WarmMcpFrame, type WarmMcpServerPort } from "../🟦️.ts";
import cases from "./stock-staging-ready.json" with { type: "json" };

for (const row of cases) test(row.name, () => {
  const children: WarmMcpServerPort[] = [];
  const requests: WarmMcpFrame[] = [];
  const accepted: number[] = [];
  let step = 0;
  const gateway = new WarmMcpGateway({
    startServer() {
      const port = { send: (frame: WarmMcpFrame) => { if (frame.id !== undefined) requests.push(frame); }, stop() {} };
      children.push(port);
      return port;
    },
    stockReady: port => {
      expect(gateway.role(port)).toBe("current");
      accepted.push(step);
    },
    toClient() {},
    log() {},
  });
  if ("modern" in row && row.modern) gateway.fromClient({ id: 1, method: "server/discover", params: {} });
  else {
    gateway.fromClient({ id: 1, method: "initialize", params: {} });
    gateway.fromClient({ method: "notifications/initialized" });
  }
  const sql = new Database(":memory:");
  try {
    for (const action of row.steps) {
      step++;
      if (action === "usable") gateway.markUsable();
      if (action === "stage" || action === "unchanged" || action === "failed") gateway.stagingFinished(action === "failed" ? 1 : 0, action === "stage");
      if (action === "ready") gateway.fromServer({ id: requests.at(-1)!.id, result: {} }, children.at(-1));
      if (action === "refused") gateway.fromServer({ id: requests.at(-1)!.id, error: { code: -32603 } }, children.at(-1));
    }
    const oracle = sql.query(`SELECT CASE
      WHEN EXISTS (SELECT 1 FROM json_each(?1) WHERE value IN ('refused','failed')) THEN NULL
      ELSE (SELECT MAX(key + 1) FROM json_each(?1) WHERE value IN ('stage','unchanged','ready'))
      END AS accepted`).get(JSON.stringify(row.steps)) as { accepted: number | null };
    expect(oracle.accepted).toBe(row.acceptedAt);
    expect(accepted).toEqual(oracle.accepted === null ? [] : [oracle.accepted]);
  } finally {
    gateway.clientClosed();
    sql.close();
  }
});
