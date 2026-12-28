import ts from "typescript";
import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const file="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪆️embedded-mount/🟦️.ts";
const source=readFileSync(file,"utf8"),tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
assert.deepEqual(tree.parseDiagnostics,[]);
const names=["bootFrameworkOsWgpu({ catalog: emptyCatalogRows, rootId: root.id, hub:","hubPluginDiscovery: { pluginIds: [\"video\"] }","dispose.discoverHubPlugins",'entry("outside")',"replaceHubPluginDiscoveryScope(null",'replaceHubPluginDiscoveryScope({ pluginIds: ["outside"] }', 'kind: "host-hub-plugin-scope-changed"',"enabled: false","enabled: true"];
for(const name of names)assert(source.includes(name),name);
console.log("PASS mounted opt-in discovery smoke TypeScript syntax and scope assertions");
