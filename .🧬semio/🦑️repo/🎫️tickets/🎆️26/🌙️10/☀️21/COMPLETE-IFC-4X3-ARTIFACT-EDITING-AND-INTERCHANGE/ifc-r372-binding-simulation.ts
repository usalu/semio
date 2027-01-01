/** 🧪 Test-only virtual R370 cut for proving the R372 preload before predecessor installation. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname,cut=resolve(root,"ifc-r372-source-cut.ts"),source=readFileSync(cut,"utf8");
assert.equal(createHash("sha256").update(source).digest("hex"),"bc92a1b7f7f66b98b015fdb021744dc94d54d8d57c3d8635212fb01900582ea4");
const marker="export function readR372Ordinary(path:string):string|undefined{";
assert.equal(source.split(marker).length,2);
const injected=source.replace(marker,"function readActual(path:string):string|undefined{")+`
import {signedTexturePreviewUpdates} from "./ifc-texture-signed-overlay.ts";
const simulatedTexture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/texture.ts");
export function readR372Ordinary(path:string):string|undefined{
 const actual=readActual(path);if(path!==simulatedTexture||actual===undefined)return actual;
 if(digest(actual)!=="bfc34955b7fe43efffdb4c78726f1ea725257a6adac20ecd65cd6795f24f2427")throw Error("Simulation requires the exact uninstalled R369 texture");
 return signedTexturePreviewUpdates(new Map([[path,actual]])).get(path);
}
`;
plugin({name:"r372-test-only-predecessor-simulation",setup(build){build.onLoad({filter:/ifc-r372-source-cut[.]ts$/u},({path})=>path===cut?{contents:injected,loader:"ts",resolveDir:root}:undefined);}});
