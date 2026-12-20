import { expect, test } from "bun:test";
import Ajv from "ajv";
import { verifySemanticDescriptorPairBytesV1 } from "@semio-tech/plugin-registry/catalog-verification/descriptor-pair";
import expected from "./🔣️.json";
import descriptor from "../../🧩️component/🔣️.json";

test("2D viewer descriptor exposes its preview and contribution routes", () => {
  const valid = new Ajv().compile({ type: "object", required: ["app", "commands", "tool"], properties: { app: { type: "string" }, commands: { type: "array", uniqueItems: true, items: { type: "string" } }, tool: { type: "string" } } });
  expect(valid(expected)).toBe(true);
  const apps = descriptor.manifest.apps as readonly { id: string; commands?: readonly { id: string }[]; tools?: readonly { id: string }[]; modes?: readonly { id: string; tools: readonly string[] }[] }[];
  const app = apps.find(row => row.id === expected.app);
  expect(app).toBeDefined();
  for (const id of expected.commands) expect(app?.commands?.some(command => command.id === id)).toBe(true);
  expect(app?.tools?.some(tool => tool.id === expected.tool)).toBe(true);
  expect(app?.modes?.some(mode => mode.id === "view" && mode.tools.includes(expected.tool))).toBe(true);
});

test("procedural descriptor JSON and pack agree", async () => {
  const json = await Bun.file(new URL("../../🧩️component/🔣️.json", import.meta.url)).bytes();
  const pack = await Bun.file(new URL("../../🧩️component/🛂️.descriptor.semio", import.meta.url)).bytes();
  expect(verifySemanticDescriptorPairBytesV1(json, pack).pluginId).toBe("procedural");
});
