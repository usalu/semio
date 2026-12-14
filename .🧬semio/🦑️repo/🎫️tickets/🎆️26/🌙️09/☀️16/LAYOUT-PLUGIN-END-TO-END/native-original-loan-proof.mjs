import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";

const shellMarker = "[TRACE] canvas-original ";
const hubEvent = "server.document.original-authorized";
const decimal = /^(0|[1-9][0-9]*)$/u;
const digest = /^[0-9a-f]{64}$/u;
const address = /^blake3:[0-9a-f]{64}$/u;
const fields = (line) => Object.fromEntries(line.trim().split(/\s+/u).filter((part) => part.includes("=")).map((part) => part.split("=", 2)));
const joinKey = (row) => [row.request, row.document, row.link, row.source].join("/");
const validJoin = (row) => [row.request, row.document, row.link, row.source].every((value) => typeof value === "string") && decimal.test(row.request) && digest.test(row.document) && digest.test(row.link) && address.test(row.source);
const unsigned = (value) => typeof value === "string" && decimal.test(value) ? BigInt(value) : undefined;

function advance(loan, row, pageBytes) {
  const offset = unsigned(row.offset);
  const bytes = unsigned(row.length);
  const total = loan.total;
  if (row.stage !== "open" && (!digest.test(row.socket ?? "") || loan.socket !== undefined && loan.socket !== row.socket)) { loan.phase = "invalid"; return; }
  if (row.stage === "opened") loan.socket = row.socket;
  if (loan.phase === "new" && row.stage === "open") loan.phase = "opening";
  else if (loan.phase === "opening" && row.stage === "opened" && offset === 0n && bytes > 0n) {
    loan.total = bytes;
    loan.phase = "reading";
  } else if (loan.phase === "reading" && row.stage === "page" && offset === loan.read && loan.read < total) {
    const remaining = total - loan.read;
    if (bytes !== (remaining < pageBytes ? remaining : pageBytes)) loan.phase = "invalid";
    else {
      loan.read += bytes;
      loan.pages++;
    }
  } else if (loan.phase === "reading" && row.stage === "verified" && loan.read === total && offset === 0n && bytes === total) loan.phase = "verified";
  else if (loan.phase === "verified" && row.stage === "closed-verified") loan.phase = "complete";
  else loan.phase = "invalid";
}

function createProof(pageBytes) {
  if (typeof pageBytes !== "bigint" || pageBytes < 1n) throw Error("Positive original page size required");
  const shellLoans = new Map();
  const hubLoans = new Map();
  return {
    shell(line) {
      const start = line.indexOf(shellMarker);
      if (start < 0) return;
      const row = fields(line.slice(start + shellMarker.length));
      if (!validJoin(row) || !digest.test(row.owner) || !digest.test(row.selector) || !decimal.test(row.instance) || !decimal.test(row.generation)) return;
      const key = joinKey(row);
      const owner = [row.instance, row.generation, row.owner, row.selector].join("/");
      const owners = shellLoans.get(key) ?? new Map();
      const loan = owners.get(owner) ?? { row, phase: "new", read: 0n, pages: 0 };
      advance(loan, row, pageBytes);
      owners.set(owner, loan);
      shellLoans.set(key, owners);
    },
    hub(line) {
      const start = line.indexOf('{"level":');
      if (start < 0 || !line.includes(hubEvent)) return;
      let event;
      try { event = JSON.parse(line.slice(start)); } catch { return; }
      if (event.event !== hubEvent || event.outcome !== "ok" || typeof event.detail !== "string") return;
      const row = { ...fields(event.detail), request: event.requestId };
      if (!validJoin(row) || !digest.test(row.socket ?? "") || !digest.test(row.frontier) || !decimal.test(row.ordinal) || !decimal.test(row.commit) || !(unsigned(row.length) > 0n)) return;
      const key = joinKey(row) + "/" + row.socket;
      hubLoans.set(key, hubLoans.has(key) ? null : row);
    },
    results() {
      const accepted = [];
      for (const [key, owners] of shellLoans) {
        if (owners.size !== 1) continue;
        const [loan] = owners.values();
        const hub = hubLoans.get(key + "/" + loan.socket);
        if (!hub) continue;
        if (loan.phase !== "complete" || loan.total !== unsigned(hub.length)) continue;
        const { request, instance, generation, owner, document, link, selector, source } = loan.row;
        accepted.push({ request, instance, generation, owner, document, link, selector, source, socket: loan.socket, frontier: hub.frontier, ordinal: hub.ordinal, commit: hub.commit, bytes: loan.total.toString(), pages: loan.pages });
      }
      return accepted;
    },
  };
}

export function originalLoanProof(shellLines, hubLines, pageBytes) {
  const proof = createProof(pageBytes);
  for (const line of shellLines) proof.shell(line);
  for (const line of hubLines) proof.hub(line);
  return proof.results();
}

async function observe(path, record) {
  for await (const line of createInterface({ input: createReadStream(path), crlfDelay: Infinity })) record(line);
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  if (process.argv.length !== 5) throw Error("Usage: native-original-loan-proof.mjs <isolated Shell log> <matching Hub log> <protocol page bytes>");
  const proof = createProof(unsigned(process.argv[4]));
  await Promise.all([observe(process.argv[2], proof.shell), observe(process.argv[3], proof.hub)]);
  const accepted = proof.results();
  console.log(JSON.stringify(accepted, null, 2));
  if (!accepted.length) process.exitCode = 1;
}
