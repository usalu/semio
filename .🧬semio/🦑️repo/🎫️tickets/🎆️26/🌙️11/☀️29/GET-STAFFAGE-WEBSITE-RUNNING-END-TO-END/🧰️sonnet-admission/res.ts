import {runtimeResolveV1} from "/Users/ueli/Documents/semio/🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
const d="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile";
for(const s of ["@semio-tech/process/artifacts/publication/sources/schema.json","@semio-tech/process/artifacts/publication/sources/schema","@semio-tech/process/routing"]){try{console.log("OK",s,await runtimeResolveV1(s,d))}catch(e){console.log("ERR",s,String(e).slice(0,600))}}
