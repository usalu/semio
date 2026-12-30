// 📇️ Stages remaining registered, non-derived v27 consumers; derived artifacts need their owners.
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = process.cwd();
const ticket = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END";
const primary = await readFile(join(root, ticket, "SELECTED-MEDIA-CHANNEL-V27-ANCHORS.mjs"), "utf8");
const staged = new Set(JSON.parse(primary.match(/const changes=(\[[\s\S]*?\]);\nconst updates/)[1]).map(edit => edit.f));
const declarations = [
  ["🌎️hub", "🌎️hub/🔖️channel-version/📇️consumers.json"],
  ["🧰️framework", "🧰️framework/🔨️modules/🛂️manifest/🔖️channel-version/📇️consumers.json"],
  ["🧰️framework/🛍️products/💻️os", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📇️consumers/🔣️.json"],
];
const patterns = [
  /appChannelVersion"?\s*:\s*(?:\{\s*"const"\s*:\s*)?(\d+)/gu,
  /"channelVersion"\s*:\s*(?:\{\s*"const"\s*:\s*)?(\d+)/gu,
  /appChannelVersion\s*===\s*(\d+)/gu,
  /APP_CHANNEL_VERSION\w*\s*=\s*(\d+)/gu,
  /CHANNEL_VERSION: u32 = (\d+)/gu,
  /app_channel_version:\s*(\d+)/gu,
  /"executionProtocol"\s*:\s*(\d+)/gu,
];
const updates = new Map(), derived = [], hostileCollisions = [], refused = [];
for (const [owner, file] of declarations) {
  const document = JSON.parse(await readFile(join(root, file), "utf8"));
  if (document.schema !== "semio.os.channel-version-consumers/v1") throw Error(`unexpected registration ${file}`);
  for (const consumer of document.consumers) {
    const file = `${owner}/${consumer.path}`;
    if (consumer.derived) { derived.push(`${file}: ${consumer.derived}`); continue; }
    if (consumer.hostileValues?.includes(27)) hostileCollisions.push(file);
    if (consumer.arbitrary || staged.has(file)) continue;
    const target = join(root, file), source = await readFile(target, "utf8"), literals = new Map(), positions = new Set();
    for (const pattern of patterns) for (const match of source.matchAll(new RegExp(pattern.source, pattern.flags))) {
      const position = match.index + match[0].length - match[1].length;
      literals.set(position, Number(match[1]));
      if (match[1] === "26") positions.add(position);
    }
    if (literals.size !== consumer.occurrences) { refused.push(`${file}: ${literals.size} literals, registered ${consumer.occurrences}`); continue; }
    const hostile = [...literals.values()].filter(value => consumer.hostileValues?.includes(value)).length;
    if (hostile !== (consumer.hostileOccurrences ?? 0)) { refused.push(`${file}: ${hostile} hostile literals, registered ${consumer.hostileOccurrences ?? 0}`); continue; }
    if (!positions.size) continue;
    let updated = source;
    for (const position of [...positions].sort((a, b) => b - a)) updated = updated.slice(0, position) + "27" + updated.slice(position + 2);
    updates.set(target, updated);
  }
}
if (process.argv.includes("--apply")) {
  if (hostileCollisions.length) throw Error(`move hostile v27 controls first: ${hostileCollisions.join(", ")}`);
  if (refused.length) throw Error(`resolve registered version drift first: ${refused.join(", ")}`);
  for (const [file, text] of updates) await writeFile(file, text);
}
else {
  console.log(`validated ${updates.size} remaining registered non-derived consumers; nothing mounted`);
  for (const path of hostileCollisions) console.log(`hostile v27 collision: ${path}`);
  for (const path of refused) console.log(`refused: ${path}`);
  for (const path of derived) console.log(`derived: ${path}`);
}
