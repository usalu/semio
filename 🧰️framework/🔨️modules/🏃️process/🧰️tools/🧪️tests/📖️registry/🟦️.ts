import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import registryDocument from "../../🔣️.json" with { type: "json" };
import registrySchema from "../../🧬️schema/🔣️.json" with { type: "json" };
import { findToolV1, readToolPinV1, readToolRegistryV1, toolCallerAllowedV1, toolForCommandV1, toolGlobMatchesV1, toolMessageV1, toolRawSpawnAllowedV1, TOOL_REGISTRY_V1 } from "../../🟦️.ts";

const root = (() => { for (let directory = dirname(fileURLToPath(import.meta.url)); ; directory = dirname(directory)) { if (existsSync(join(directory, "MODULE.bazel"))) return directory; if (dirname(directory) === directory) return process.cwd(); } })();
const clone = (): any => JSON.parse(JSON.stringify(registryDocument));

describe("tool registry document", () => {
  test("validates against its schema with a third-party validator", () => {
    const ajv = new (Ajv as any)({ strict: false, allErrors: true });
    expect(ajv.validate(registrySchema, registryDocument)).toBe(true);
    expect(TOOL_REGISTRY_V1.tools.length).toBe(registryDocument.tools.length);
  });
  test("registers every tool the repository leans on", () => {
    for (const id of ["repo", "bun", "bazel", "nx", "cargo", "go", "uv", "python", "dotnet", "cmake", "ninja", "tsc", "vite", "vitest", "playwright", "tectonic", "wasm-opt", "jco", "docker", "git", "gh"]) expect(findToolV1(id)).toBeDefined();
  });
  test("gives every command one owner and resolves aliases", () => {
    expect(toolForCommandV1("bunx")?.id).toBe("bun");
    expect(toolForCommandV1("/usr/bin/python3")?.id).toBe("python");
    expect(toolForCommandV1("cargo.exe")?.id).toBe("cargo");
    expect(toolForCommandV1("unknown")).toBeUndefined();
  });
  test("refuses duplicate ids, shared commands and unknown via tools", () => {
    const duplicate = clone(); duplicate.tools.push(duplicate.tools[1]);
    expect(() => readToolRegistryV1(duplicate)).toThrow("duplicate tool");
    const shared = clone(); shared.tools[2].commands.push("bun");
    expect(() => readToolRegistryV1(shared)).toThrow("belongs to");
    const via = clone(); via.tools.find((tool: any) => tool.id === "tsc").locate[1].via = "nope";
    expect(() => readToolRegistryV1(via)).toThrow("tool-registry-invalid-locates-through-unknown-tool");
    const bad = clone(); bad.tools[0].id = "Bad Id";
    expect(() => readToolRegistryV1(bad)).toThrow("invalid");
  });
  test("points at files that exist: adapters, installers and pin sources", () => {
    for (const tool of TOOL_REGISTRY_V1.tools) {
      expect(existsSync(join(root, tool.adapter)) || tool.adapter.includes("🧰️tools/")).toBe(true);
      if (tool.provision.installer !== undefined) expect(existsSync(join(root, tool.provision.installer))).toBe(true);
      const pin = readToolPinV1(tool, root);
      if (tool.pin.state === "pinned" || tool.pin.state === "constrained") expect(pin.version).not.toBeNull();
      if (tool.pin.digests !== undefined) expect(pin.digests.length).toBeGreaterThan(0);
      if (tool.pin.state === "floating") expect(tool.pin.gap).toBeDefined();
    }
  });
  test("reads the pins from the existing pin files instead of copying them", () => {
    const bun = readToolPinV1(findToolV1("bun")!, root), go = readToolPinV1(findToolV1("go")!, root);
    const bunFile = JSON.parse(readFileSync(join(root, findToolV1("bun")!.pin.digests!.file), "utf8")).definitions.Release.const;
    expect(bun.version).toBe(bunFile.version);
    expect(bun.digests.map(row => row.sha256).sort()).toEqual(bunFile.distributions.map((row: any) => row.sha256).sort());
    expect(go.digests.every(row => /^[a-f0-9]{64}$/u.test(row.sha256))).toBe(true);
    expect(new Set(go.digests.map(row => `${row.platform}-${row.architecture}`)).size).toBe(6);
  });
  test("renders every message in both languages with placeholders filled", () => {
    for (const key of Object.keys(TOOL_REGISTRY_V1.messages) as Array<keyof typeof TOOL_REGISTRY_V1.messages>) {
      const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/gu)].map(match => match[1]).sort();
      expect(placeholders(TOOL_REGISTRY_V1.messages[key].en)).toEqual(placeholders(TOOL_REGISTRY_V1.messages[key].de));
    }
    expect(toolMessageV1("unknownTool", { tool: "x", known: "a, b" }, "de")).toBe("Unbekanntes Werkzeug x. Registrierte Werkzeuge: a, b.");
    expect(toolMessageV1("unknownTool", { tool: "x", known: "a" }, "en")).toContain("Unknown tool x");
  });
  test("matches globs and decides callers and raw spawns", () => {
    expect(toolGlobMatchesV1("a/**/c.ts", "a/b/d/c.ts")).toBe(true);
    expect(toolGlobMatchesV1("a/*/c.ts", "a/b/d/c.ts")).toBe(false);
    expect(toolGlobMatchesV1("**/🧪️tests/**", "x/🧪️tests/y.ts")).toBe(true);
    const micromamba = findToolV1("micromamba")!, cargo = findToolV1("cargo")!;
    expect(toolCallerAllowedV1(micromamba, "✏️s/🔌️plugins/x/🏭️generator/🟦️.ts")).toBe(false);
    expect(toolCallerAllowedV1(micromamba, "✏️s/🔌️plugins/x/🧪️tests/🟦️.ts")).toBe(true);
    expect(toolCallerAllowedV1(cargo, "✏️s/🔌️plugins/x/🏭️generator/🟦️.ts")).toBe(true);
    expect(toolRawSpawnAllowedV1(cargo, cargo.adapter)).toBe(true);
    expect(toolRawSpawnAllowedV1(cargo, "✏️s/x/🟦️.ts")).toBe(false);
  });
});

/** 📣️ Production policy admits only same-owner secondary commands with closed argv. */
test("declared invocations reject foreign primary duplicate and open rows",()=>{
 const valid=clone(),bun=valid.tools.find((tool:{id:string})=>tool.id==="bun");expect(readToolRegistryV1(valid).tools.find(tool=>tool.id==="bun")?.invocations).toEqual([{command:"bunx",prefix:["x"]}]);
 for(const invocations of [[{command:"node",prefix:["x"]}],[{command:"bun",prefix:["x"]}],[{command:"bunx",prefix:["x"]},{command:"bunx",prefix:["x"]}]]){const document=clone();document.tools.find((tool:{id:string})=>tool.id==="bun").invocations=invocations;expect(()=>readToolRegistryV1(document)).toThrow("invocation command");}
 for(const invocations of [null,[{command:"bunx",prefix:[]}],[{command:"bunx",prefix:["x"],target:"node"}],[{command:"bunx",prefix:["\u0000"]}]]){const document=clone();document.tools.find((tool:{id:string})=>tool.id==="bun").invocations=invocations;expect(new Ajv({strict:false}).validate(registrySchema,document)).toBe(false);expect(()=>readToolRegistryV1(document)).toThrow("invalid");}
});

test("live inventory mutations preserve the tool ownership contract",()=>{
 const rows=JSON.parse(readFileSync(new URL("./inventory.json",import.meta.url),"utf8"));
 for(const row of rows){
  const registry=clone(),first=registry.tools[0],bun=registry.tools.find((entry:any)=>entry.id==="bun");
  switch(row.mutation){
   case "translated-summary":first.summary.de="Geänderte Beschreibung";break;
   case "reordered":registry.tools.reverse();break;
   case "additional-tool":registry.tools.push({...first,id:"fixture-tool",commands:["fixture-tool"]});break;
   case "duplicate-id":registry.tools.push({...first,commands:["fixture-tool"]});break;
   case "shared-command":registry.tools.push({...first,id:"fixture-tool"});break;
   case "unknown-via":first.locate=[{kind:"script",via:"missing-tool",path:"probe.js",prefix:[]}];break;
   case "primary-invocation":bun.invocations[0].command=bun.commands[0];break;
   case "duplicate-capacity":{const entry=registry.tools.find((tool:any)=>tool.capacity.rules?.length);entry.capacity.rules.push(entry.capacity.rules[0]);break;}
   default:throw Error(row.mutation);
  }
  if(row.accepted)expect(readToolRegistryV1(registry).tools).toEqual(registry.tools);
  else expect(()=>readToolRegistryV1(registry)).toThrow();
 }
});
