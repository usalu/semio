/** 📮️ Writes the request bodies of the quiz client's reads (course, leaderboard, handle) as files for `ab`. Usage: node bodies.ts <directory> */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
const base = process.argv[3];
const ROOT = join(import.meta.dirname, "../../../../../../../..");
const { ProctorClient } = await import(join(ROOT, "🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🛂️proctor/🟦️.ts"));
const sent: { path: string; body: string }[] = [];
const { transport } = await import(join(ROOT, "🎓️teaching/🛂️proctor/🧪️tests/🏋️capacity/🚚️transport/🟦️.ts"));
const real = transport(base, "198.51.100.10");
const client = new ProctorClient(() => ({ async send(request: { path: string; body?: string | Uint8Array }) { if (request.path === "/instance") return real.send(request); sent.push({ path: request.path, body: typeof request.body === "string" ? request.body : new TextDecoder().decode(request.body) }); throw new Error("captured"); } }), "architecture");
await client.course(undefined).catch(() => undefined);
await client.leaderboard({ period: "all-time" }, undefined).catch(() => undefined);
await client.handle("Ada", undefined).catch(() => undefined);
for (const [index, name] of ["course", "leaderboard", "handle"].entries()) if (sent[index]) writeFileSync(join(process.argv[2], `${name}.json`), sent[index].body ?? "");
console.log(sent.map((one) => `${one.path} ${one.body.slice(0, 150)}`).join("\n"));
