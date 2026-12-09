import {join} from "node:path";
import {activationComponentDigestV1,activationFilesDigest,activationArtifactDigestV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import {readActivationReceipt} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import {artifactFiles} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {PREVIEW2_VENDOR_RELATIVE} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import {MODULE_SHARD_DIRECTORY} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import {FONT_ASSET} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
const base="/Users/ueli/Documents/semio/.cache/b/p/m",modules=join(base,"browser/prototype/modules"),receipt=readActivationReceipt(process.argv[2]??join(base,"browser/prototype/runtime/react/raster/activation"));
const support=new Map<string,string>();for(const d of [PREVIEW2_VENDOR_RELATIVE,MODULE_SHARD_DIRECTORY])for(const [n,p] of artifactFiles(join(modules,d)))support.set(join(d,n),p);
support.set(FONT_ASSET,join(base,"infinite/prototype/fonts",FONT_ASSET));
const s=await activationFilesDigest(support);
for(const row of receipt.plugins){const c=await activationComponentDigestV1(join(modules,process.argv[3]??'🖨️raster'));console.log(row.pluginId,row.artifactSha256,activationArtifactDigestV1(s,c),activationArtifactDigestV1(s,c)===row.artifactSha256);}
