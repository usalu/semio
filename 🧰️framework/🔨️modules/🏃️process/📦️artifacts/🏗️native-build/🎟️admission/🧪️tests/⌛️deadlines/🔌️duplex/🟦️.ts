import { once } from "node:events";
import { createServer, type Socket } from "node:net";
import { createInterface } from "node:readline";
import { brokerEndpointV1 } from "../../../🟦️.ts";
import { hermeticEnvironmentV1 } from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

/** 🔌️ Exercises the scheduler over a native duplex endpoint with a broker independent of the Rust scheduler. */
export async function exchangeSchedulerBrokerV1(scheduler: string, node: string, directory: string, refusal?: string) {
  const endpoint = brokerEndpointV1(), operations: string[] = [], sockets = new Set<Socket>(), grants = new Set<ReturnType<typeof setTimeout>>();
  let complete!: () => void;
  const reported = new Promise<void>(resolve => { complete = resolve; });
  const server = createServer(socket => {
    sockets.add(socket);
    socket.on("error", () => socket.destroy());
    socket.once("close", () => { sockets.delete(socket); complete(); });
    const lines = createInterface({ input: socket, crlfDelay: Infinity });
    lines.on("line", (line: string) => {
      const { op } = JSON.parse(line) as { op: string };
      operations.push(op);
      if (op === "admit") {
        socket.write(JSON.stringify({ v: 1, op: "verdict", admitted: false, progress: 0 }) + "\n");
        grants.add(setTimeout(() => {
          if (socket.destroyed) return;
          if (refusal) {
            socket.end(JSON.stringify({ v: 1, op: "refused", reason: refusal, predictedBytes: 629145600, allowanceBytes: 536870912 }) + "\n");
            return;
          }
          socket.write(JSON.stringify({ v: 1, op: "verdict", admitted: true }) + "\n");
        }, fixture.waitMilliseconds));
      }
      if (op === "done") socket.end();
    });
  });
  const listening = once(server, "listening");
  server.listen(endpoint);
  await listening;
  try {
    const child = Bun.spawn([scheduler, node, "-e", `setTimeout(() => {}, ${fixture.compilerMilliseconds})`, "--", "--crate-name", "broker_duplex", "--crate-type", "lib", "broker_duplex.rs", "--out-dir", directory], {
      env: hermeticEnvironmentV1({ SEMIO_BUILD_BROKER: endpoint, SEMIO_BUILD_PASS: "broker-duplex" }),
      stdout: "ignore",
      stderr: "pipe",
    });
    let timedOut = false;
    const timeout = setTimeout(() => {
      timedOut = true;
      for (const socket of sockets) socket.destroy();
      child.kill();
      complete();
    }, fixture.exchangeMilliseconds);
    try {
      const stderr = new Response(child.stderr).text();
      const [exit] = await Promise.all([child.exited, reported]);
      return { exit, operations, timedOut, stderr: await stderr };
    } finally { clearTimeout(timeout); }
  } finally {
    for (const grant of grants) clearTimeout(grant);
    for (const socket of sockets) socket.destroy();
    await new Promise<void>(resolve => server.close(() => resolve()));
  }
}
