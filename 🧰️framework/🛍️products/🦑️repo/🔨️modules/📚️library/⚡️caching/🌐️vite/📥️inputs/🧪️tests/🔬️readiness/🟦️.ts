import {test,expect} from "bun:test";
import {join,relative} from "node:path";
import {mkdtemp, rm, writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import {withViteArtifactInputsV1} from "../../🟦️.ts";
import {captureViteArtifactInputsV1} from "../../📸️capture/🟦️.ts";
import {frameworkOsViteArtifactInputsV1} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import {stageRepositoryArtifacts,withRepositoryArtifactDestinationV1} from "../../../../📦️artifacts/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {createIssuedResourceControlV1,createRequestedIssuedResourceControlV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";


const repository = await privateRepositoryWorkspaceV1();
const schema = {
  type: "object",
  additionalProperties: false,
  required: ["version", "paths", "cases"],
  properties: {
    version: {const: 1},
    paths: {type: "array", minItems: 4, maxItems: 4, uniqueItems: true, items: {type: "string"}},
    cases: {const: ["missing", "valid", "wrong-owner", "cancelled"]},
  },
};

test("managed renderer and font inputs admit together and retain cancellation custody", async () => {
  expect(new Ajv({strict: true}).validate(schema, fixture)).toBe(true);
  await repository.prepare("leases", "products");
  const source = join(await repository.scratch("vite-"), "fixture.bin");
  await writeFile(source, "isolated fixture content");

  const invoke = <T,>(body: Parameters<typeof repository.invoke<T>>[0]) =>
    repository.invoke(body, {owner: "vite-private-input-law", maximumElapsedMilliseconds: 150000});
  const withProducts = <T,>(body: Parameters<typeof withRepositoryCacheStoreV1<T>>[4]) =>
    invoke(original =>
      withRepositoryCacheStoreV1(repository.root, "products", original,
        createIssuedResourceControlV1(original, "fixture:products", 0), body));
  const requests = await withProducts(async store =>
    frameworkOsViteArtifactInputsV1(store.root, {
      version: 1, mode: "prototype", renderer: "react", command: "serve", engines: "renderer",
    }));
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE expected(path TEXT PRIMARY KEY)");
    for (const path of fixture.paths) {
      db.query("INSERT INTO expected VALUES(?)").run(path);
    }
    const expected = db.query<{path: string}, []>("SELECT path FROM expected ORDER BY path").all();
    const actual = await withProducts(async store =>
      requests.map(row => relative(store.root, row.path).replaceAll("\\", "/")).sort());
    expect(actual).toEqual(expected.map(row => row.path));
  } finally {
    db.close();
  }

  const publish = (rows: typeof requests) => withProducts(async (store, phase) => {
    for (const request of rows) {
      await withRepositoryArtifactDestinationV1({
        workspace: repository.root, invocation: store.invocation,
        storage: store.storage, control: store.control, phaseControl: phase, directory: request.path,
      }, destination => stageRepositoryArtifacts(destination, request.owner, new Map([["fixture.bin", source]])));
    }
  });

  let called = false;
  const read = (rows = requests, signal?: AbortSignal) => withProducts(async (store, phase) => {
    const control = signal ? createRequestedIssuedResourceControlV1(phase, 0, signal) : phase;
    return withViteArtifactInputsV1({
      workspace: repository.root, invocation: store.invocation, store, control, requests: rows,
    }, async () => { called = true; });
  });
  const expectRefusal = async (result: Promise<unknown>) => {
    await expect(result).rejects.toThrow();
    expect(called).toBe(false);
  };

  await publish(requests.slice(0, 3));
  await expectRefusal(read());
  await publish(requests.slice(3));
  await read();
  expect(called).toBe(true);
  called = false;

  const wrongOwner = requests.map((row, index) => index === 0 ? {...row, owner: row.owner + ":foreign"} : row);
  await expectRefusal(read(wrongOwner));
  await expectRefusal(read(requests, AbortSignal.abort(new Error("fixture cancellation"))));

  const request = requests[0]!;
  const fixtureDigest = createHash("sha256").update("isolated fixture content").digest("hex");
  const capture = (files: ReadonlyMap<string, string>) => withProducts(async (store, control) => {
    const temporary = await mkdtemp(join(store.root, "vite-capture-"));
    try {
      const privateInputs = await captureViteArtifactInputsV1({
        workspace: repository.root, invocation: store.invocation, store, control, temporary,
        requests: [request], expectedArtifactDigests: new Map([[request.path, files]]),
      });
      expect(privateInputs.rootFor(request.path)).not.toBe(request.path);
      privateInputs.sealProjection();
      await privateInputs.recheck();
    } finally { await rm(temporary, {recursive: true, force: true}); }
  });
  const captureFailure = (error: unknown): boolean => error instanceof Error && (
    error.message.startsWith("Previously verified Vite artifact differs") ||
    (error instanceof AggregateError && error.errors.some(captureFailure)) ||
    captureFailure(error.cause)
  );
  for (const files of [new Map([["fixture.bin", "0".repeat(64)]]), new Map([["other.bin", fixtureDigest]])]) {
    expect(await capture(files).then(() => false, captureFailure)).toBe(true);
  }
  await capture(new Map([["fixture.bin", fixtureDigest]]));
}, 180000);
