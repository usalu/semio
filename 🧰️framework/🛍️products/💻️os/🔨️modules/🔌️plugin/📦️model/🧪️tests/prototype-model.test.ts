import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname, join, relative, resolve} from "node:path";
import {componentStageTargetV1} from "../../🖨️describe/🧩️component-stage/🟦️.ts";
import fixture from "./prototype-model.json" with {type:"json"};

const workspace = resolve(import.meta.dir, "../../../../../../..");
const declared = (variant:string) => JSON.parse(readFileSync(join(workspace, `✏️s/🧑‍💻dev/🎭️variants/${variant}/🧬️schema/🔣️.json`), "utf8")).components.plugins;
const xlsx = declared("📕️stdio-xlsx"), gltf = declared("🧊️stdio-gltf");
const subjects = [{selected:xlsx, authored:xlsx[0]}, ...gltf.map((authored:(typeof gltf)[number]) => ({selected:gltf, authored}))];
const ordinary = "🌎️hub/🧩️compositions/🗄️stdio/🧩️component/📦️packages/🦀️rust/Cargo.toml";
const file = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
const source = file.slice(file.indexOf("export function describeComponentModelV1("), file.indexOf("/** 📦️ Creates and publishes"));
const code = new Bun.Transpiler({loader:"ts"}).transformSync(source.replace(/^export /u, "") + "\nreturn describeComponentModelV1;");

for (const {selected, authored} of subjects) for (const row of fixture.filter(row => row.target === "alternate" || !selected.some((plugin:{pluginId:string}) => plugin.pluginId === "stdio"))) test(`${row.name}: ${authored.alternatePackage}`, async () => {
  const alternate = row.target === "alternate", mode = "mode" in row ? row.mode : "prototype";
  const owner = alternate ? authored.alternatePackage : "semio-hub-stdio-component";
  const pluginId = alternate ? authored.pluginId : "stdio";
  const packageId = alternate ? authored.componentPackageId : "semio:stdio";
  const manifest = join(workspace, alternate ? authored.manifest : ordinary);
  const proof = Object.freeze({}), invocation = Object.freeze({}), control = Object.freeze({});
  const intent = {mode, pluginId, cratePath:relative(workspace, dirname(manifest))};
  const scope = {
    options:{workspace, invocation, preparedCut:row.held ? proof : undefined, storage:{recheck:async () => {}, backing:{root:"/linked"}}},
    describing:new Set(), allowed:new Map([[manifest, {manifest, packageName:owner, packageId, intent}]]),
    retainedBytes:0, records:new Map(), pending:new Set(), failures:[],
  };
  const db = new Database(":memory:");
  let described = false;
  const ports = {
    live:() => scope, withIssuedResourceOperationV1:async (_:unknown, body:() => unknown) => body(),
    buildModePolicy:() => ({cargoProfile:mode}), requireComponentSourceV1:() => ({sourceRoot:workspace}),
    requireNativeStoragePathV1:(_:unknown, path:string) => path, dirname, join, protocol:{receipt:"receipt.json"},
    componentProfileV1:() => mode, componentStageTargetV1,
    requirePreparedVariantPluginsV1:(held:unknown, caller:unknown, operation:unknown) => {
      expect([held, caller, operation]).toEqual([proof, invocation, control]);
      return selected;
    },
    describeComponentStageV1:async (_:unknown, __:unknown, target:{pluginId:string;packageName:string;packageId:string;role:string}) => {
      expect(target).toMatchObject({pluginId, packageName:owner, packageId, role:"plugin"});
      described = true;
      return {jsonBytes:new Uint8Array([1]), packBytes:new Uint8Array([2])};
    },
    CATALOG_DESCRIPTOR_MAX_BYTES:1024, policy:{maximumOutputBytes:1024}, verifySemanticDescriptorPairBytesV1:() => {},
  };
  try {
    const oracle = db.query("SELECT NOT (?1 AND NOT ?2) AS allowed").get(Number(alternate), Number(row.held)) as {allowed:number};
    expect(row.accepted).toBe(Boolean(oracle.allowed));
    const describe = new Function(...Object.keys(ports), code)(...Object.values(ports));
    const run = describe({}, {package:{manifest, name:owner}, pass:{profile:mode}, wasm:"/linked/component.wasm"},
      {control, signal:new AbortController().signal}, {});
    if (row.accepted) await run;
    else await expect(run).rejects.toThrow("Missing authored component kind");
    expect(described).toBe(row.accepted);
  } finally { db.close(); }
});
