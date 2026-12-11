import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./wgpu-workspace-clipboard-host.json";
import { createWgpuPageHostIo } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts";

test("clipboard publications settle in order and a refusal leaves the next write available", async () => {
  const oracle = new Database(":memory:");
  const descriptor = Object.getOwnPropertyDescriptor(navigator, "clipboard");
  const attempted: string[] = [];
  const published: string[] = [];
  const gate = Promise.withResolvers<void>();
  let first: Promise<string> | undefined;
  let second: Promise<string> | undefined;
  try {
    Object.defineProperty(navigator, "clipboard", { configurable: true, value: {
      async writeText(text: string) {
        attempted.push(text);
        if (text === fixture.writes[0]!.text) {
          await gate.promise;
          throw new Error("clipboard refused by the host");
        }
        published.push(text);
      },
    } });
    const host = createWgpuPageHostIo();
    const publish = (text: string) => host(JSON.stringify({ op: "write-clipboard", text }));
    first = publish(fixture.writes[0]!.text);
    second = publish(fixture.writes[1]!.text);
    await new Promise(resolve => setImmediate(resolve));
    expect(attempted).toEqual([fixture.writes[0]!.text]);
    expect(published).toEqual([]);
    gate.resolve();
    expect((await Promise.allSettled([first, second])).map(row => row.status)).toEqual(["rejected", "fulfilled"]);
    const expected = oracle.query<{ text: string }, [string]>(
      "SELECT value ->> '$.text' AS text FROM json_each(?) WHERE value ->> '$.accepted' = 1 ORDER BY value ->> '$.sequence'",
    ).all(JSON.stringify(fixture.writes)).map(row => row.text);
    expect(published).toEqual(expected);
  } finally {
    gate.resolve();
    await Promise.allSettled([first, second]);
    if (descriptor) Object.defineProperty(navigator, "clipboard", descriptor);
    else Reflect.deleteProperty(navigator, "clipboard");
    oracle.close();
  }
});
