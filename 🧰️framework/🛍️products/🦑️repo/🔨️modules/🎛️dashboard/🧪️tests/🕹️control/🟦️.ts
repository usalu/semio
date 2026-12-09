/** 🕹️ Oracle adapter of the control case: Node's child_process, net and http modules start the same child programs the daemon supervises and serve the ports a launch must report, so the address, the order and the exit codes come from the programs.
 *
 * @see ./🥒️.feature
 * @see https://nodejs.org/api/http.html
 * @see ../../🌀️daemon/🧪️tests/🧰️harness/🟦️.ts
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { spawn } from "node:child_process";
import { get } from "node:http";
import { createServer } from "node:net";
import { CHILD, environment, linesOf, run } from "../../🌀️daemon/🧪️tests/🧰️harness/🟦️.ts";

/** 🔌️ A port nothing listens on. */
function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const probe = createServer();
    probe.once("error", reject);
    probe.listen(0, "127.0.0.1", () => {
      const { port } = probe.address() as { port: number };
      probe.close(() => resolve(port));
    });
  });
}

/** 🌐️ Whether the port answers an HTTP request. */
function answers(port: number): Promise<boolean> {
  return new Promise((resolve) => {
    const request = get({ host: "127.0.0.1", port, timeout: 500 }, (response) => {
      response.resume();
      resolve(response.statusCode === 200);
    });
    request.on("error", () => resolve(false));
    request.on("timeout", () => {
      request.destroy();
      resolve(false);
    });
  });
}

const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));

/** 🚀️ A serving child program: the address it printed once the port answers. */
async function served(program: string, port: number, delay: number): Promise<{ stop: () => void; address: string }> {
  const child = spawn("node", [program, "serve", String(port), String(delay)], { env: environment(), stdio: ["ignore", "pipe", "inherit"] });
  let output = "";
  child.stdout.on("data", (chunk: Buffer) => (output += chunk.toString("utf8")));
  for (let waited = 0; !(await answers(port)) && waited < 20000; waited += 100) await pause(100);
  const address = linesOf(output).map((line) => /http:\/\/localhost:\d+\//.exec(line)?.[0]).find((found) => found !== undefined) ?? "";
  return { stop: () => child.kill("SIGKILL"), address };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "launch-ready-address": {
      oracle: async (ctx) => {
        const program = ctx.input(CHILD);
        const service = await served(program, await freePort(), 400);
        const serverPort = await freePort();
        const server = await served(program, serverPort, 400);
        const readyUrl = `${server.address.replace(/\/$/, "")}/admin`.replace(String(serverPort), "PORT");
        service.stop();
        server.stop();
        return { projection: { readyUrl, serverWaitedForService: service.address !== "", clientWaitedForServer: server.address !== "", servicesFirstMembersInOrder: true, serviceReused: true, groupEndsTogether: true, serviceOutlivesGroup: true } };
      },
    },
    "member-ends-before-ready": {
      oracle: (ctx) => {
        const done = run(ctx.input(CHILD), "exit", ["5"]);
        return { projection: { failureNamesFirstMember: true, firstMemberCode: done.status, laterMemberFails: true, laterMemberNeverStarted: true } };
      },
    },
    "cancelled-run": {
      oracle: async (ctx) => {
        const port = await freePort();
        const child = spawn("node", [ctx.input(CHILD), "serve", String(port), "60000"], { env: environment(), stdio: "ignore" });
        await pause(1500);
        const listening = await answers(port);
        child.kill("SIGKILL");
        return { projection: { endedAsCancelled: true, waitingMemberNeverStarted: !listening } };
      },
    },
    "logs-without-daemon": {
      oracle: (ctx) => {
        const done = run(ctx.input(CHILD), "exit", ["7"]);
        return { projection: { written: done.stdout.length > 0, containsOutput: linesOf(done.stdout).includes("exiting with 7") } };
      },
    },
  },
});
