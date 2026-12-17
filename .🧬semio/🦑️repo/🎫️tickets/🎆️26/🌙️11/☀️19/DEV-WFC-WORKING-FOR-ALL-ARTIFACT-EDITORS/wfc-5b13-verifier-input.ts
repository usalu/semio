import {readFileSync,statSync} from "node:fs";
import {join,resolve} from "node:path";

const workspace=resolve("."),state="/Volumes/SemioWFC-State",cut="5b131f38a02bf2a5ce6c8b6bedf5095024954dc5655d380643447879a22ee14f",cratePath="🌎️hub/🧩️compositions/🀄️wfc/🧩️component/📦️packages/🦀️rust",variant=process.argv[2],rosterPath=process.argv[3];
if(!rosterPath||process.env.SEMIO_MACHINE_STATE_DIRECTORY!==state||!["bitmap","grid2d","wfc2d","grid3d","wfc3d"].includes(variant??""))throw Error("Exact state and WFC variant required");
const load=(path:string)=>import(resolve(workspace,path));
const [{repositoryCachePartitionRootDataV1},{sourceCutProductsRootV1},{browserProductRootsV1},{fontAssetPublicationRootV1},{componentModelLayoutV1,componentModelGenerationPathV1},{artifactFiles}]=await Promise.all([
 load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"),
 load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts"),
 load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/🟦️.ts"),
 load("🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️publication/🟦️.ts"),
 load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts"),
 load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts")]);
const products=repositoryCachePartitionRootDataV1(workspace,"products");if(products!==join(state,"b/p/m"))throw Error("Exact alternate product root required");
const identity={version:1,sourceDigest:cut},cutRoot=sourceCutProductsRootV1(products,identity),roots=browserProductRootsV1(workspace,"prototype",identity),module=join(roots.modules,"🀄️wfc"),completion=join(roots.modules,".c/🀄️wfc/completion.json"),browserReceipt=join(roots.modules,".r/🀄️wfc/receipt.json"),activation=join(roots.runtime,"react",variant!,"activation/🔣️receipt.json");
const proof=JSON.parse(readFileSync(completion,"utf8"));if(proof.sourceCutDigest!==cut||proof.plugin!=="wfc"||proof.package!=="semio-hub-wfc-component"||proof.cratePath!==cratePath||proof.profile!=="prototype"||!/^[a-f0-9]{24}$/.test(proof.modelGeneration))throw Error("Exact WFC singleton completion required");
const model=componentModelGenerationPathV1(componentModelLayoutV1(cutRoot,{version:1,mode:"prototype",pluginId:"wfc",cratePath}),proof.modelGeneration);
const support=new Map<string,string>();for(const prefix of ["🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim","🧵️shard"])for(const [name,path] of artifactFiles(join(roots.modules,prefix)))support.set(prefix+"/"+name,path);
const font="🔤️guestslim-typst-fonts.bin";support.set(font,join(fontAssetPublicationRootV1(cutRoot,"prototype"),font));
const expectedSupportNames=JSON.parse(readFileSync(rosterPath,"utf8"));if(!Array.isArray(expectedSupportNames)||expectedSupportNames.some(name=>typeof name!=="string")||new Set(expectedSupportNames).size!==support.size||expectedSupportNames.length!==support.size||expectedSupportNames.some(name=>!support.has(name)))throw Error("Independently established support roster differs");
const member={package:"semio-hub-wfc-component",componentReceipt:join(model,"🧾️receipt.json"),sources:join(model,"🧾️sources.json"),rawWasm:join(model,"📦️component.wasm"),transpileReceipt:join(module,"🧾️transpile.json")};
for(const path of [browserReceipt,activation,...Object.values(member).slice(1),...support.values()])if(!statSync(path).isFile())throw Error("Complete published evidence required: "+path);
console.log(JSON.stringify({expectedCut:cut,expectedVariant:variant,expectedCratePath:cratePath,completion,browserReceipt,activation,moduleDirectory:module,support:[...support].map(([name,path])=>({name,path})),expectedSupportNames,members:[member]},null,2));
