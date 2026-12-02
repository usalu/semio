import { randomBytes } from "node:crypto";
import { createConnection } from "node:net";
import assert from "node:assert/strict";

const expected = process.argv[2] ?? "pass";
assert.ok(expected === "pass" || expected === "proxy-refusal");
const upstream = Number(process.argv[3] ?? 6086);
const preview = Number(process.argv[4] ?? 6114);
assert.ok([upstream, preview].every(port => Number.isInteger(port) && port > 0 && port < 65536));

function handshake(port, originPort) {
  return new Promise((resolve, reject) => {
    let response = "";
    const socket = createConnection(port, "127.0.0.1", () => {
      socket.write([
        "GET /semio-stream-mux HTTP/1.1",
        "Host: 127.0.0.1:" + port,
        "Origin: http://127.0.0.1:" + originPort,
        "Connection: Upgrade",
        "Upgrade: websocket",
        "Sec-WebSocket-Version: 13",
        "Sec-WebSocket-Key: " + randomBytes(16).toString("base64"),
        "Sec-WebSocket-Protocol: semio.stream-mux.v1",
        "",
        "",
      ].join("\r\n"));
    });
    socket.setEncoding("utf8");
    socket.setTimeout(5000, () => socket.destroy());
    socket.on("data", chunk => {
      response += chunk;
      if (response.includes("\r\n\r\n")) socket.destroy();
    });
    socket.on("error", reject);
    socket.on("close", () => resolve({
      status: Number(/^HTTP\/1\.1 (\d{3})/u.exec(response)?.[1] ?? 0),
      protocol: /^Sec-WebSocket-Protocol: ([^\r\n]+)/imu.exec(response)?.[1],
    }));
  });
}

const [direct, proxied, mismatched] = await Promise.all([
  handshake(upstream, upstream),
  handshake(preview, preview),
  handshake(preview, upstream),
]);
console.log(JSON.stringify({ direct, proxied, mismatched }));
assert.deepEqual(direct, { status: 101, protocol: "semio.stream-mux.v1" });
assert.deepEqual(proxied, expected === "pass" ? direct : { status: 0, protocol: undefined });
if (expected === "pass") assert.notEqual(mismatched.status, 101);
