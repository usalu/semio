import {createHash} from "node:crypto";
import {blake3} from "@noble/hashes/blake3.js";
import {mkdir} from "node:fs/promises";

const root=process.cwd(),catalog="🌎️hub/🗿️artifact-authority/🔏️trusted-catalog",schema=`${root}/${catalog}/🧬️schema`,out=`${root}/${catalog}/🧾️descriptor/💾️retained-assets/🧩️grouped-module/🧪️tests`;
const {encodeComponentReceiptV1}=await import(`${root}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts`);
const fixture=await Bun.file(`${schema}/🧩️group-transport/🧪️tests/🔣️.json`).json(),roster=structuredClone(fixture.roster),transport=structuredClone(fixture.transport),sha=b=>createHash("sha256").update(b).digest("hex"),hex=b=>Buffer.from(b).toString("hex"),contents={},contentsText={};
const descriptor=Buffer.from("verified merged descriptor\n");roster.descriptorSha256=sha(descriptor);transport.descriptor.sha256=sha(descriptor);transport.descriptor.byteLength=descriptor.length;
const entries=new Map(),add=(path,bytes)=>entries.set(path,Buffer.from(bytes));
for(const name of ["example/🌉️bridge.js","example/🟨️.js","example/🔣️.json","🪞️vendor/🔤️guestslim-typst-fonts.bin"])add(name,`verified ${name}\n`);
add("example/🛂️.descriptor.semio",descriptor);
const factories=transport.factories.map(row=>{
 const base=row.package.replaceAll("-","_"),prefix=`example/${base}`,receipt=Buffer.from(encodeComponentReceiptV1(row.receipt)),sources=Buffer.from(`sources ${row.component}\n`),transpile=Buffer.from(`transpile ${row.component}\n`),core=`${prefix}.core.wasm`;
 add(`${prefix}.component.json`,receipt);add(`${prefix}.sources.json`,sources);add(`${prefix}.transpile.json`,transpile);add(`${prefix}.js`,`js ${row.component}\n`);add(core,`core ${row.component}\n`);
 return {component:row.component,package:row.package,apps:row.apps,componentSha256:row.componentFile.sha256,receiptSha256:sha(receipt),sourcesSha256:sha(sources),transpileSha256:sha(transpile),cores:[core]};
});
const files=[...entries].sort((a,b)=>Buffer.compare(Buffer.from(a[0]),Buffer.from(b[0]))).map(([path,data])=>{const s=sha(data);contents[s]=data.toString("base64");contentsText[s]=data.toString("utf8");return {path,byteLength:data.length,sha256:s,blake3:hex(blake3(data))};});
const manifest={schema:"semio.hub.grouped-plugin-module/v1",pluginId:transport.pluginId,packageId:transport.packageId,version:"1.0.0",sourceCutDigest:transport.sourceCutDigest,descriptorSha256:transport.descriptor.sha256,defaultComponent:"editors",moduleDirectory:"example",entry:"example/🌉️bridge.js",factories,files},bytes=Buffer.from(`${JSON.stringify(manifest)}\n`),record={path:"packages/example/module.json",byteLength:bytes.length,sha256:sha(bytes),blake3:hex(blake3(bytes))};
await mkdir(out,{recursive:true});await Bun.write(`${out}/🔣️.json`,`${JSON.stringify({roster,transport,manifest,record,contents,contentsText,expected:{version:manifest.version,defaultComponent:manifest.defaultComponent,factories,files},cases:["exact","manifest-hash","manifest-noncanonical","wrong-cut","wrong-factory","wrong-receipt","wrong-files","missing-blob","wrong-blob","wrong-blake3","extra-field"]},null,2)}\n`);
