import { randomBytes } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { journey, openFile } from "./🐍️journey-lib.mjs";

await journey("natural-open-phases", async (_, { context, open, out, lines }) => {
  await context.route("**/*renderer*.js", async (route) => {
    const response = await route.fetch();
    let body = await response.text();
    if (!body.includes("natural-file.importer-unavailable")) return route.fulfill({ response, body });
    const edits = [
      ["await settleProgramRetirements();\n        return picked;", "console.log('OPEN-PHASE picked'); await settleProgramRetirements(); console.log('OPEN-PHASE retired');\n        return picked;"],
      ["resolveOwner: async (route) => {", "resolveOwner: async (route) => { console.log('OPEN-PHASE route', JSON.stringify(route));"],
      ["importInto: async (owner2, picked, task) => {", "importInto: async (owner2, picked, task) => { console.log('OPEN-PHASE owner', owner2.app.id);"],
      ["const sourceOf = (secret) => secret === null ? picked", "console.log('OPEN-PHASE bytes', picked.size, input.maximumBytes, paged !== null); const sourceOf = (secret) => secret === null ? picked"],
      ["create: (secret) => owner2.handle.createApp(owner2.app.id, paged === null ? void 0 : { tag: \"natural-source\", val: { declaration: paged.declaration, extent: sourceOf(secret).size } }),", "create: async (secret) => { console.log('OPEN-PHASE create-start'); const id = await owner2.handle.createApp(owner2.app.id, paged === null ? void 0 : { tag: 'natural-source', val: { declaration: paged.declaration, extent: sourceOf(secret).size } }); console.log('OPEN-PHASE created', id); return id; },"],
      ["importBytes: (freshInstanceId, secret, signal) => paged !== null ? openPaged(freshInstanceId, paged.declaration, sourceOf(secret), signal, task.progress) : importMedia(freshInstanceId, input.port, input.descriptor, secret === null ? bytes2 : withOpenSecretV1(secret, bytes2), signal),", "importBytes: async (freshInstanceId, secret, signal) => { console.log('OPEN-PHASE import-start'); const result = await (paged !== null ? openPaged(freshInstanceId, paged.declaration, sourceOf(secret), signal, task.progress) : importMedia(freshInstanceId, input.port, input.descriptor, secret === null ? bytes2 : withOpenSecretV1(secret, bytes2), signal)); console.log('OPEN-PHASE imported'); return result; },"],
      ["commit: async (owner2, instanceId, task) => {", "commit: async (owner2, instanceId, task) => { console.log('OPEN-PHASE commit');"],
    ];
    for (const [from, to] of edits) {
      if (!body.includes(from)) throw new Error(`missing instrumentation ${from.slice(0, 40)}`);
      body = body.replace(from, to);
    }
    await route.fulfill({ response, body });
  });
  const page = await open();
  const png = await sharp(randomBytes(450 * 450 * 3), { raw: { width: 450, height: 450, channels: 3 } }).png().toBuffer();
  const file = join(out, "large.png");
  writeFileSync(file, png);
  await openFile(page, file);
  await page.waitForTimeout(30000);
  console.log(lines.filter((line) => line.includes("OPEN-PHASE")).join("\n"));
}, { boot: false });
