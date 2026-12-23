/** 🪜️ A second reading of the fault bounds: the whole chain kept aside and cut once must equal cutting after every level, as the engine does. */
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";

type Level = Record<string, string>;
const kept = fixture.kept;

function bounded(chain: Level[]): Level[] {
  if (chain.length <= 2 * kept + 1) return chain;
  const middle = chain.slice(kept, -kept);
  const count = middle.reduce((sum, level) => sum + (level["code"] === "omitted" ? Number(level["count"]) : 1), 0);
  return [...chain.slice(0, kept), { code: "omitted", count: String(count) }, ...chain.slice(-kept)];
}

function message(text: string): string {
  const bytes = new TextEncoder().encode(text);
  if (bytes.length <= 2 * fixture.bytes) return text;
  const boundary = (at: number) => (bytes[at]! & 0xc0) !== 0x80;
  let head = fixture.bytes;
  let tail = bytes.length - fixture.bytes;
  while (!boundary(head)) head -= 1;
  while (!boundary(tail)) tail += 1;
  const decoder = new TextDecoder();
  return `${decoder.decode(bytes.slice(0, head))} … ${decoder.decode(bytes.slice(tail))}`;
}

test.each(fixture.nestings)("%i levels stay bounded and counted", (nesting) => {
  const whole = Array.from({ length: nesting }, (_, index): Level => ({ code: "item", index: String(index) }));
  const stepwise = [...whole].reverse().reduce<Level[]>((chain, level) => bounded([level, ...chain]), []);
  expect(stepwise).toEqual(bounded(whole));
  expect(stepwise.length).toBeLessThanOrEqual(2 * kept + 1);
  expect(stepwise.reduce((sum, level) => sum + (level["code"] === "omitted" ? Number(level["count"]) : 1), 0)).toBe(nesting);
  expect([stepwise[0], stepwise.at(-1)]).toEqual([whole[0], whole.at(-1)]);
});

test.each(fixture.messages)("a repeated %s keeps both ends", (piece, times) => {
  const text = (piece as string).repeat(times as number);
  const cut = message(text);
  expect(new TextEncoder().encode(cut).length).toBeLessThanOrEqual(2 * fixture.bytes + 5);
  expect(text.startsWith(cut.split(" … ")[0]!)).toBe(true);
  expect(text.endsWith(cut.split(" … ").at(-1)!)).toBe(true);
});
