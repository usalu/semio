import { expect, test } from "bun:test";
import Ajv from "ajv";
import { seedDevHubTestPeopleV1 } from "../🟦️.ts";
import catalog from "../🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

type Call = { command: string; args: string[]; input: string; data: string | undefined };

function recorder(status: number, stderr = "") {
  const calls: Call[] = [];
  const spawn = ((command: string, args: string[], options: { input: string; env: Record<string, string | undefined> }) => {
    calls.push({ command, args, input: options.input, data: options.env.OS_HUB_DATA });
    return { status, signal: null, stderr };
  }) as never;
  return { calls, spawn };
}

const hub = { origin: "http://127.0.0.1:8787", binaryPath: "/hub/os-hub", dataRoot: "/hub/data", environment: {} };

test("the authored test people satisfy their schema", () => {
  expect(new Ajv({ strict: true }).compile(schema)(catalog)).toBe(true);
});

test("seeding runs the operator command once per person and keeps passwords off arguments and reports", () => {
  const { calls, spawn } = recorder(0), lines: string[] = [];
  seedDevHubTestPeopleV1(hub, line => lines.push(line), spawn);
  expect(calls).toEqual(catalog.people.map(person => ({ command: hub.binaryPath, args: ["credential", "set", "--email", person.email, "--display-name", person.displayName], input: person.password, data: hub.dataRoot })));
  for (const person of catalog.people) expect(lines.join("\n") + calls.map(call => call.args.join(" ")).join("\n")).not.toContain(person.password);
});

test("seeding refuses a Hub that is not loopback and redacts a failing command", () => {
  const remote = recorder(0);
  expect(() => seedDevHubTestPeopleV1({ ...hub, origin: "https://hub.example.test" }, () => {}, remote.spawn)).toThrow("loopback");
  expect(remote.calls).toEqual([]);
  const failing = recorder(1, `rejected ${catalog.people[0]!.password}`);
  expect(() => seedDevHubTestPeopleV1(hub, () => {}, failing.spawn)).toThrow("rejected ***");
});
