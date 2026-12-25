/** 🧪️ Hub API checks without a browser: accounts, spaces, roles, blobs, one edit of about 4 MB with referenced payloads, reconnect, and the same data after a restart.
 * Usage (cwd: the source copy): bun <this file> before|after <origin> <kind id> <state.json> */
import { createHash, randomBytes } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [phase, origin, kindId, stateFile] = process.argv.slice(2) as ["before" | "after", string, string, string];
const load = (path: string) => import(join(process.cwd(), path));
const os = "🧰️framework/🛍️products/💻️os/🔨️modules", probe = await load(`${os}/📇️directory/🧪️testkit/📡️client-probe/🟦️.ts`);
const { DEV_HUB_TEST_PEOPLE_V1: people } = await load("🌎️hub/🚀️local-bootstrap/👷️dev-owner/🧑️test-people/🟦️.ts");
const { referencePayloads, restorePayloads, payloadReferences } = await load("🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/🟦️.ts");
const { directoryCommandRequestJson, sealDirectoryCommandRequestV1 } = await load("🧰️framework/🔨️modules/📇️directory/🚪️io/📝️text/🟦️.ts");
const { createSpaceCommandV1 } = await import(Bun.resolveSync("@semio-tech/framework/directory/spaces", join(process.cwd(), os, "📇️directory")));
const results: { name: string; pass: boolean; detail: unknown }[] = [];
const check = (name: string, pass: boolean, detail: unknown = null): void => { results.push({ name, pass, detail }); console.log(`${pass ? "PASS" : "FAIL"} ${name}${pass ? "" : " " + JSON.stringify(detail)?.slice(0, 600)}`); };
const guarded = async (name: string, body: () => Promise<void>): Promise<void> => { try { await body(); } catch (error) { check(name, false, String(error).slice(0, 500)); } };
const exact = (row: any) => ({ ...row, diff: { ...row.diff, payload: Uint8Array.from(row.diff.payload) }, inverse: { ...row.inverse, payload: Uint8Array.from(row.inverse.payload) } });
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const blob = (space: string, hash: string, token: string | undefined, method: string, body?: Uint8Array) => fetch(`${origin}/spaces/${encodeURIComponent(space)}/blobs/${hash}`, { method, headers: { ...(token ? { authorization: `Bearer ${token}` } : {}), ...(body ? { "content-type": "application/octet-stream" } : {}) }, ...(body ? { body } : {}) });
const [userA, userB] = people as readonly { email: string; password: string }[];
const signIn = (person: { email: string; password: string }) => probe.hubProbeSignIn(origin, person.email, person.password, "apiprobe");
const member = (token: string, spaceId: string, role: string) => probe.hubProbeCall(origin, "POST", "/directory/commands", token, directoryCommandRequestJson(sealDirectoryCommandRequestV1(randomBytes(16).toString("hex"), { kind: "upsert-member", spaceId, email: userB!.email, role })));

if (phase === "before") {
  const wrong = await probe.hubProbeCall(origin, "POST", "/auth/sessions", undefined, JSON.stringify({ schema: "semio.hub.auth.credential-sign-in/v1", email: userA!.email, password: "not-the-password", deviceInstanceId: `apiprobe${randomBytes(10).toString("hex")}`, clientClass: "browser" }));
  check("a wrong password is refused", wrong.status === 401 || wrong.status === 403, { status: wrong.status });
  const [a, b] = [await signIn(userA!), await signIn(userB!)];
  check("both test people sign in", a !== b);
  const made = await probe.hubProbeCall(origin, "POST", "/directory/commands", a, directoryCommandRequestJson(sealDirectoryCommandRequestV1(randomBytes(16).toString("hex"), createSpaceCommandV1("Api Probe", "studio", "private"))));
  const space = String(made.json?.events?.find((event: any) => event?.body?.kind === "space.created")?.body?.spaceId ?? "");
  check("A creates a private space", made.status === 202 && space.length > 0, { status: made.status, text: made.text.slice(0, 200) });
  const outsider = await probe.hubProbeCall(origin, "GET", `/spaces/${encodeURIComponent(space)}/artifact-creations`, b);
  check("an outsider sees no creation catalogue", outsider.status >= 400 && outsider.status < 500, { status: outsider.status });
  const catalogue = await probe.hubProbeCreationCatalog(origin, a, space);
  check(`the catalogue offers ${kindId}`, catalogue.kinds.some((kind: { kindId: string }) => kind.kindId === kindId), catalogue.kinds.map((kind: { kindId: string }) => kind.kindId));
  const document = await probe.hubProbeCreateArtifact(origin, a, space, catalogue.generationId, kindId, "Api Probe Document");
  check("A creates a document", document.artifactId.length > 0, document);

  check("B is shared in as spectator", (await member(a, space, "spectator")).status === 202);
  const [envelope] = [{ mutation_id: `probe-${document.artifactId}-large`, document_id: document.artifactId, actor: "", dependencies: [], observed: null, target: [], timestamp: { actor: 1, physical_ms: Date.now(), logical: 0 }, transaction: null, verb: null, line: null }];
  const left = await probe.hubProbeOpenDocument(origin, a, space, document.artifactId, "apiprobe-a");
  const schema = left.plan.artifact.schema as string;
  const rows = Array.from({ length: 17 }, (_, index) => ({ ...envelope, mutation_id: `${envelope!.mutation_id}-${index}`, dependencies: index === 0 ? [] : [`${envelope!.mutation_id}-${index - 1}`], diff: { schema, payload: new Uint8Array(randomBytes(240_000)) }, inverse: { schema, payload: new Uint8Array() } }));
  const total = rows.reduce((sum, row) => sum + row.diff.payload.length, 0), { envelopes, blobs } = referencePayloads(rows, total);
  const lone = { ...envelopes[0], mutation_id: `${envelope!.mutation_id}-early` };
  check("the 4 MB edit is cut into references", blobs.size === rows.length && total > 4_000_000, { blobs: blobs.size, total });
  const [first] = [...blobs.entries()] as [string, Uint8Array][];
  check("a missing blob is reported as absent", (await blob(space, first![0], a, "HEAD")).status === 404);
  const early = await left.submitEnvelopes(900, [lone]);
  check("an edit whose blob is missing is refused", !early.accepted, early.ack);
  check("a spectator may not upload", (await blob(space, first![0], b, "PUT", first![1])).status === 403);
  check("nobody uploads without signing in", [401, 403].includes((await blob(space, first![0], undefined, "PUT", first![1])).status));
  check("bytes under a foreign hash are refused", (await blob(space, first![0], a, "PUT", new Uint8Array(randomBytes(4_096)))).status >= 400);
  const started = Date.now(), stored: number[] = [];
  for (const [hash, bytes] of blobs) stored.push((await blob(space, hash, a, "PUT", bytes)).status);
  check("A uploads every payload", stored.every(status => status >= 200 && status < 300), stored);
  const right = await probe.hubProbeOpenDocument(origin, b, space, document.artifactId, "apiprobe-b");
  check("B's plan is read-only", right.plan.grant?.write === false && right.plan.surface?.role === "viewer", { grant: right.plan.grant, role: right.plan.surface?.role });
  const accepted = await left.submitEnvelopes(901, envelopes);
  check("the Hub accepts the 4 MB edit", accepted.accepted, accepted.ack);
  await guarded("the 4 MB edit reaches B byte for byte", async () => {
    await right.relayed(rows.at(-1)!.mutation_id);
    const arrived = right.relayedEnvelopes().filter((row: { mutation_id: string }) => row.mutation_id.startsWith(envelope!.mutation_id)).map(exact);
    const loaded = new Map<string, Uint8Array>();
    for (const reference of payloadReferences(arrived)) loaded.set(reference.hash, new Uint8Array(await (await blob(space, reference.hash, b, "GET")).arrayBuffer()));
    const restored = arrived.map((row: unknown) => restorePayloads(row, loaded));
    check("the 4 MB edit reaches B byte for byte", restored.length === rows.length && restored.every((row: any, index: number) => sha(row.diff.payload) === sha(rows[index]!.diff.payload)), { restored: restored.length, milliseconds: Date.now() - started });
  });
  const refused = await right.submit(0, "");
  check("the Hub refuses the spectator's own write", !refused.accepted, refused.ack);
  left.close(); right.close();
  await guarded("A reconnects and edits on", async () => {
    const again = await probe.hubProbeOpenDocument(origin, a, space, document.artifactId, "apiprobe-a2");
    const next = await again.submitEnvelopes(902, [{ ...envelope, mutation_id: `${envelope!.mutation_id}-after`, dependencies: [rows.at(-1)!.mutation_id], diff: { schema, payload: Array.from(randomBytes(64)) }, inverse: { schema, payload: [] } }]);
    check("A reconnects and edits on", next.accepted, next.ack);
    again.close();
  });
  const promoted = await member(a, space, "author");
  check("B becomes author and may upload", promoted.status === 202 && (await blob(space, first![0], b, "PUT", first![1])).status < 300, { status: promoted.status });
  writeFileSync(stateFile, JSON.stringify({ space, document: document.artifactId, last: rows.at(-1)!.mutation_id, after: `${envelope!.mutation_id}-after`, schema, blobs: [...blobs].map(([hash, bytes]: [string, Uint8Array]) => ({ hash, sha256: sha(bytes) })) }));
} else {
  const state = JSON.parse(readFileSync(stateFile, "utf8")) as { space: string; document: string; after: string; schema: string; blobs: { hash: string; sha256: string }[] };
  const [a, b] = [await signIn(userA!), await signIn(userB!)];
  check("both people sign in after the restart", a !== b);
  const kept = await Promise.all(state.blobs.map(async row => sha(new Uint8Array(await (await blob(state.space, row.hash, b, "GET")).arrayBuffer())) === row.sha256));
  check("every payload survived the restart", kept.every(Boolean), kept.filter(value => !value).length);
  await guarded("the document opens cold and takes an edit", async () => {
    const opened = await probe.hubProbeOpenDocument(origin, b, state.space, state.document, `apiprobe-cold-${Date.now()}`);
    const edit = await opened.submitEnvelopes(1, [{ mutation_id: `${state.after}-${Date.now()}`, document_id: state.document, actor: "", dependencies: [state.after], observed: null, target: [], diff: { schema: state.schema, payload: Array.from(randomBytes(64)) }, inverse: { schema: state.schema, payload: [] }, timestamp: { actor: 1, physical_ms: Date.now(), logical: 0 }, transaction: null, verb: null, line: null }]);
    check("the document opens cold and takes an edit", edit.accepted, edit.ack);
    opened.close();
  });
}
const failed = results.filter(row => !row.pass).length;
console.log(`${results.length - failed} of ${results.length} passed`);
process.exit(failed === 0 ? 0 : 1);
