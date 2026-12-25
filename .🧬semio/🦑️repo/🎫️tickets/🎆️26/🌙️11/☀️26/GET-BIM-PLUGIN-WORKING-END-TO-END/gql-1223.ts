import {readFileSync} from "node:fs";
import {parse} from "/Users/ueli/Documents/semio/node_modules/graphql/index.mjs";
try{parse(readFileSync(process.argv[2]!,"utf8"));console.log("gql ok")}catch(e){console.log(String(e).slice(0,300))}
