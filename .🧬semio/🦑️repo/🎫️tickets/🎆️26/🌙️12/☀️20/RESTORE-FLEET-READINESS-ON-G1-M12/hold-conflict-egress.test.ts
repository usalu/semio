/** 🛟️ Inbound collision must preserve local custody without exporting the lost bytes while held. */
import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {pathToFileURL} from "node:url";

const ticket = import.meta.dir;
let root = ticket;
while (!existsSync(join(root, ".git"))) {
  const parent = dirname(root);
  if (parent === root) throw Error("repository root unavailable");
  root = parent;
}
const source = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const replica = await import(pathToFileURL(join(source, "🔁️replica/🟦️.ts")).href);
const journal = await import(pathToFileURL(join(source, "📒️journal/🟦️.ts")).href);
const conflicts = await import(pathToFileURL(join(source, "🔁️replica/📣️conflicts/🟦️.ts")).href);
const loss = await import(pathToFileURL(join(source, "🔁️replica/🗃️lost-layout/🟦️.ts")).href);
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const contract = JSON.parse(readFileSync(join(ticket, "hold-conflict-egress.json"), "utf8"));

for (const scenario of contract.cases) test(scenario.name, async () => {
  const scratch = mkdtempSync(join(ticket, "🗑️generated", "hold-conflict-"));
  const now = Date.now();
  const worktree = join(scratch, "tree"), storeRoot = join(scratch, "store");
  const controls = join(worktree, ".cache", "f"), boot = join(controls, "boot");
  mkdirSync(boot, {recursive: true});
  mkdirSync(storeRoot);
  const target = join(worktree, contract.path), incoming = join(scratch, "peer");
  writeFileSync(target, contract.losing);
  utimesSync(target, (now - 20_000) / 1000, (now - 20_000) / 1000);
  writeFileSync(incoming, contract.winning);
  writeFileSync(join(boot, "rebaseline.json"), JSON.stringify({version: 1, sequence: 1, by: "heal-test", atMs: now}));
  const request = join(controls, "publication-hold.json");
  if (scenario.held) writeFileSync(request, JSON.stringify({version: 1, held: true}));
  const peerDigest = sha(contract.winning), losingDigest = sha(contract.losing);
  try {
    await journal.writeBlobV1(storeRoot, "peer", peerDigest, incoming);
    const hlc = journal.formatHlcV1({ms: now - 1000, counter: 0}, "peer");
    await journal.appendEventsV1(storeRoot, "peer", [{version: 1, hlc, operation: "put", path: contract.path, sha256: peerDigest, bytes: Buffer.byteLength(contract.winning), executable: false, base: null}]);
    const opened = await replica.openReplicaV1({worktree, storeRoot, originId: "held", groupId: "test", pollMilliseconds: 10, scanSeconds: 900, debounceMilliseconds: 5, persistMilliseconds: 0, now: () => now + 60_000});
    try {
      await replica.followOnceV1(opened);
      const local = await conflicts.readLocalConflictsV1({directory: controls, storeRoot, originId: "held", now: () => now});
      expect(readFileSync(target, "utf8")).toBe(contract.winning);
      const receipt = local.find((row: {loserSha256: string}) => row.loserSha256 === losingDigest);
      expect(receipt).toBeDefined();
      expect(readFileSync(loss.lostCopyV1(opened.paths.lost, hlc, contract.path), "utf8")).toBe(contract.losing);
      const egress = async () => ({
        ledger: (await conflicts.readStoreConflictsV1(storeRoot, "held")).length,
        losingBlobExported: existsSync(journal.blobPathV1(storeRoot, losingDigest)),
      });
      expect(await egress()).toEqual(scenario.expected);
      if (scenario.held) {
        rmSync(request);
        await replica.tendConflictsV1(opened);
        expect(await egress()).toEqual(scenario.expected);
      }
    } finally { await replica.closeReplicaV1(opened); }
  } finally { rmSync(scratch, {recursive: true, force: true}); }
}, 30_000);
