import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { LOCAL_HUB_SESSION_ENDPOINT_V1, parseLocalHubSessionAnswerV1 } from "@semio-tech/framework/directory/local-session";
import { VITE_RUNTIME_CHANNELS_ENV_V1 } from "@semio-tech/repo-lib/dev";
import { semioLocalHubSessionVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🟦️.ts";

const cases = JSON.parse(await readFile(new URL("./local-hub-broker-route.json", import.meta.url), "utf8"));
let payload: unknown;
const secret = "0".repeat(64);
const broker = Bun.serve({
  port: 0, hostname: "127.0.0.1",
  fetch(request) {
    assert.equal(request.headers.get("authorization"), "Bearer " + secret);
    return Response.json(payload);
  },
});
const channel = { name: "os-local-hub-session", endpoint: new URL("session", broker.url).href, secret };
process.env[VITE_RUNTIME_CHANNELS_ENV_V1] = JSON.stringify([channel]);
const bridge = createServer();
semioLocalHubSessionVitePlugin().configureServer({ middlewares: {
  use(handler) { bridge.on("request", (request, response) => handler(request, response, () => { response.statusCode = 404; response.end(); })); },
} });
try {
  bridge.listen(0, "127.0.0.1");
  await once(bridge, "listening");
  const address = bridge.address();
  assert.ok(address && typeof address !== "string");
  for (const row of cases) {
    payload = row.broker;
    const response = await fetch(`http://127.0.0.1:${address.port}${LOCAL_HUB_SESSION_ENDPOINT_V1}`);
    assert.equal(response.status, row.expectStatus);
    if (response.ok) {
      assert.equal(response.headers.get("cache-control"), "no-store");
      const answer = await response.json();
      assert.equal(answer.offered, row.expectOffered);
      assert.deepEqual(parseLocalHubSessionAnswerV1(answer), row.expectOffered ? { token: row.broker.token, userId: row.broker.userId } : null);
    }
  }
  console.log(`Verified ${cases.length} local broker HTTP responses`);
} finally {
  broker.stop();
  bridge.close();
}
