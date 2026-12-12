import {relieveHomeLaneV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts";
const moved=await relieveHomeLaneV1(process.env,{workspace:"/Users/ueli/Documents/semio",expectedBytes:4*1024**3,key:"cargo|/Users/ueli/Documents/semio|test|profile=dev|--features=original-actor-context-testing,-p=semio-plugin-runtime-ops|",write:line=>console.log(line)});
console.log("image after:",moved);
