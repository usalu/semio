import { createHash } from "node:crypto";
import { readFileSync, readdirSync } from "node:fs";

const ticket = new URL("./", import.meta.url);
const sources = [
  "📦️browser-matrix-policy.mjs",
  "📦️release-browser-revision.mjs",
  "📦️site-evidence.mjs",
  "🐍️archive-5000.mjs",
  "🐍️browser-matrix.mjs",
  "🐍️cold-editor-transfer.mjs",
  "🐍️export-cancellation.mjs",
  "🐍️export-checks.mjs",
  "🐍️note-json-delivery.mjs",
  "🐍️note-title-crash-recovery.mjs",
  "🧫️paged-note-json.json",
  "🧫️release-browser-dependencies.json",
];

/** 🧬️ Identifies the browser harness source used to qualify the static site. */
export function releaseBrowserRevision(read = readFileSync) {
  const journeys = readdirSync(ticket).filter(name => /^🐍️journeys?(?:-.+)?\.mjs$/u.test(name));
  const fixture = JSON.parse(read(new URL("🧫️release-browser-dependencies.json", ticket)).toString());
  const workspace = new URL("../../../../../../../", ticket);
  const entries = [
    ...[...sources, ...journeys, ...fixture.ticketFiles].map(path => [`ticket:${path}`, new URL(path, ticket)]),
    ...fixture.workspaceFiles.map(path => [`workspace:${path}`, new URL(path, workspace)]),
  ];
  const inventory = entries.sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0).map(([path, url]) => [path, createHash("sha256").update(read(url)).digest("hex")]);
  return createHash("sha256").update(JSON.stringify(inventory)).digest("hex");
}
