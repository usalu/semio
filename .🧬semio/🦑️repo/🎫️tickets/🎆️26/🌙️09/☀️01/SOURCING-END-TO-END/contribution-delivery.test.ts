import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import { globSync } from "glob";
import { ContributionStore } from "../../../../../../../🧰️framework/🔨️modules/🧩️contribution-store/🟦️.ts";
import { contributionDefinitionModulesV1, streamContributionDefinitionsV1, type ContributionDeliveryCommandV1 } from "../../../../../../../🧰️framework/🔨️modules/🧩️contribution-store/🚚️delivery/🟦️.ts";
import protocol from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📨️contribution-protocol/🔣️.json" with { type: "json" };

const digest = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");
const currentPack = () => globSync("✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/*/🧩️component/🔣️.json")
  .flatMap(file => JSON.parse(readFileSync(file, "utf8")).manifest.topicContributions)
  .map(topicContribution => ({ topicContribution }));
const authored = new Set(["beams", "slabs", "windows", "reuse"]);

test("the current Sourcing catalogue streams in one acknowledged generation", async () => {
  const ajv = new Ajv2020({ strictSchema: false });
  const validate = ajv.compile({ ...protocol, $id: "urn:semio:contributions" });
  void validate;
  const validators = {
    beginContribution: ajv.compile({ $ref: "urn:semio:contributions#/$defs/begin" }),
    contributionPage: ajv.compile({ $ref: "urn:semio:contributions#/$defs/page" }),
    activateContributions: ajv.compile({ $ref: "urn:semio:contributions#/$defs/activate" }),
  };
  const modules = contributionDefinitionModulesV1(currentPack(), "sourcing.module", "sourcing-curation", authored);
  expect(modules).toHaveLength(9);
  const store = new ContributionStore(digest);
  const names = new Map<string, number>();
  let pages = 0, active: string[] = [], lastProgress = 0;
  await streamContributionDefinitionsV1({
    generation: "test-current-closure", modules, digest, current: () => true,
    progress: state => { expect(state.bytes).toBeGreaterThanOrEqual(lastProgress); lastProgress = state.bytes; },
    send: async (command) => {
      expect(validators[command.id](command.args)).toBe(true);
      if (command.id === "beginContribution") names.set(command.args.hash, command.args.bytes);
      if (command.id === "contributionPage") {
        pages++;
        expect(store.put({ ...command.args, bytes: names.get(command.args.hash)! })).not.toHaveProperty("refused");
      }
      if (command.id === "activateContributions") {
        active = command.args.roster.map(({ moduleId, definitionHash }) => {
          expect(store.get(definitionHash)).toBe(modules.find(module => module.moduleId === moduleId)?.definition);
          return moduleId;
        });
      }
    },
  });
  const expected = currentPack().filter(entry => entry.topicContribution.topic === "sourcing.module").map(entry => entry.topicContribution.payload.moduleId).sort();
  expect([...active, "beams", "slabs", "windows"].sort()).toEqual(expected);
  expect(pages).toBe(114);
});

test("refusal or retirement between pages keeps the accepted catalogue", async () => {
  const source = "x".repeat(8191) + "数" + "tail";
  for (const retire of [true, false]) {
    const accepted = ["previous"], commands: ContributionDeliveryCommandV1[] = [];
    let current = true;
    await expect(streamContributionDefinitionsV1({
      generation: "new", modules: [{ moduleId: "demo", definition: source }], digest, current: () => current,
      send: async command => {
        commands.push(command);
        if (command.id === "contributionPage") {
          if (!retire) throw new Error("transport-refused");
          current = false;
        }
        if (command.id === "activateContributions") accepted.push(...command.args.roster.map(row => row.moduleId));
      },
    })).rejects.toThrow(retire ? "contribution-delivery.retired" : "transport-refused");
    expect(commands.map(command => command.id)).toEqual(["beginContribution", "contributionPage"]);
    expect(accepted).toEqual(["previous"]);
  }
});

test("unsupported compact modules and duplicate IDs cannot silently disappear", () => {
  const entry = (moduleId: string, definitionJson?: string) => ({ topicContribution: { topic: "sourcing.module", payload: { appId: "sourcing-curation", moduleId, definitionJson } } });
  expect(() => contributionDefinitionModulesV1([entry("unbundled")], "sourcing.module", "sourcing-curation", authored)).toThrow("contribution-delivery.compact-unavailable");
  expect(() => contributionDefinitionModulesV1([entry("same", "x"), entry("same", "y")], "sourcing.module", "sourcing-curation", authored)).toThrow("contribution-delivery.duplicate-module");
});

test("cancelled catalogue transfer keeps the previous pack until an explicit retry", async () => {
  const { createContributionsPublisher } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/🟦️.ts");
  const owner = { pluginId: "sourcing", appId: "editor", instanceId: 7, consumedTopics: ["sourcing.module"] };
  const expected = ["initial", "replacement", "replacement"];
  let cancel = true;
  const calls: string[] = [];
  const publisher = createContributionsPublisher<string>({
    registryGeneration: value => value,
    buildPack: (_, value) => value,
    install: async (_, value) => {
      calls.push(value);
      if (value === "replacement" && cancel) return "cancelled";
    },
  });
  expect((await publisher.publish(owner, "initial")).status).toBe("installed");
  expect((await publisher.publish(owner, "replacement")).status).toBe("cancelled");
  expect((await publisher.publish(owner, "replacement")).status).toBe("cancelled");
  expect(publisher.installedFor(owner)).toBe("initial");
  cancel = false;
  expect(publisher.retry({ ...owner, instanceId: 8 })).toBe(false);
  expect(publisher.retry(owner)).toBe(true);
  expect((await publisher.publish(owner, "replacement")).status).toBe("installed");
  expect(calls).toEqual(expected);
});

test("the reusable UTF-8 staging buffer is sized by the largest module", async () => {
  const sources = ["ASCII", "Bäume 🪵 森"], seen: string[] = [];
  let previousBacking: ArrayBufferLike | undefined;
  await streamContributionDefinitionsV1({
    generation: "bounded",
    modules: sources.map((definition, index) => ({ moduleId: "test-" + index, definition })),
    current: () => true,
    digest: bytes => {
      expect(bytes.buffer.byteLength).toBe(3 * Math.max(...sources.map(source => source.length)));
      expect(previousBacking === undefined || previousBacking === bytes.buffer).toBe(true);
      previousBacking = bytes.buffer;
      seen.push(Buffer.from(bytes).toString("utf8"));
      return digest(bytes);
    },
    send: async () => {},
  });
  expect(seen).toEqual(sources);
});


test("an empty replacement clears only the scoped streamed receiver", async () => {
  const fixture = (await import("./contribution-clear-cases-dec28.json")).default;
  const { createContributionsPublisher } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/🟦️.ts");
  const active = new Map<number, string[]>(), rosters: string[][] = [];
  const publisher = createContributionsPublisher({
    registryGeneration: (json: string) => json,
    buildPack: (_: unknown, json: string) => json,
    install: async (receiver, json, _environment, current) => streamContributionDefinitionsV1({
      generation: "fixture", current, digest, modules: contributionDefinitionModulesV1(JSON.parse(json), fixture.topic, fixture.appId, new Set()),
      send: async command => { if (command.id === "activateContributions") { const next = command.args.roster.map(row => row.moduleId); active.set(receiver.instanceId, next); if (receiver.instanceId === 7) rosters.push(next); } },
    }),
  });
  const first = JSON.stringify(fixture.first), empty = JSON.stringify(fixture.empty);
  const a = { pluginId: "sourcing", appId: "editor", instanceId: 7, consumedTopics: [fixture.topic] }, b = { ...a, instanceId: 8 };
  expect((await publisher.publish(a, first)).status).toBe("installed");
  expect((await publisher.publish(b, first)).status).toBe("installed");
  expect((await publisher.publish(a, empty)).status).toBe("installed");
  expect(rosters).toEqual(fixture.expectedRosters);
  expect(active.get(8)).toEqual(["demo"]);
});


test("definition scope selects its canonical payload owner before validation", async () => {
  const fixture = (await import("./contribution-owner-dec28.json")).default;
  for (const row of fixture.cases) {
    const select = () => contributionDefinitionModulesV1(row.pack, fixture.topic, fixture.owner, new Set(fixture.authored));
    if (row.error) expect(select).toThrow(row.error);
    else expect(select()).toEqual(row.expected);
  }
});


test("both mounted Sourcing roles declare the native canonical owner", async () => {
  const fixture = (await import("./contribution-owner-dec28.json")).default;
  const ts = (await import("typescript")).default;
  const path = "✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/🚀️entry/🟦️.ts";
  const tree = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  let expression = "";
  const visit = (node: import("typescript").Node) => {
    if (ts.isPropertyAssignment(node) && node.name.getText(tree) === "definitionContributionScope") expression = node.initializer.getText(tree);
    ts.forEachChild(node, visit);
  };
  visit(tree); expect(expression).not.toBe("");
  const scope = new Function("authoredModuleIds", `return (${expression})`)(new Set(fixture.authored)) as (id: string) => { topic: string; payloadAppId: string } | undefined;
  for (const id of fixture.mountedApps) expect(scope(id)).toMatchObject({ topic: fixture.topic, payloadAppId: fixture.owner });
  expect(scope(fixture.foreignApp)).toBeUndefined();
  expect(currentPack().every(entry => entry.topicContribution.payload.appId === fixture.owner)).toBe(true);
  const native = readFileSync("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🦀️.rs", "utf8");
  expect(native).toContain(`pub const SOURCING_CURATION_APP_ID: &str = "${fixture.owner}";`);
});
