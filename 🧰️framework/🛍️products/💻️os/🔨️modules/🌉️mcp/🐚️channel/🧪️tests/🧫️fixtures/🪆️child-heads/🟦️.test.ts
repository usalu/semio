/** 🧪️ Bun execution of the shared shell member fixture, its bytes checked against `Buffer`'s base64. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { decodeShellAppCommand, shellAppFrameToJson } from "@semio-tech/framework/mcp/channel";

const fixture = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8")) as { command: object; reply: { members: { key: string; pack: string }[] }; bytes: number[][] };

test("the shell reads the member command and answers every member", () => {
  expect(decodeShellAppCommand(new TextEncoder().encode(JSON.stringify(fixture.command)))).toEqual({ kind: "readChildHeads" });
  const members = fixture.reply.members.map((member, index) => ({ key: member.key, pack: new Uint8Array(fixture.bytes[index]!) }));
  expect(shellAppFrameToJson({ kind: "childHeads", members })).toEqual(fixture.reply as unknown as Record<string, unknown>);
  expect(fixture.reply.members.map((member) => [...Buffer.from(member.pack, "base64")])).toEqual(fixture.bytes);
});
