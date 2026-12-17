import {expect,test} from "bun:test";
import vectors from "./server-networks.json";
import {serverNetworksV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🌐️networks/🟦️.ts";
test("server networks remain independent of signed host rendering",()=>{
 const interfaces=Object.fromEntries(vectors.map((v,i)=>[String(i),[{address:v.address,family:"IPv4",internal:false,cidr:`${v.address}/${v.prefix}`}]]));
 expect(serverNetworksV1({network:undefined} as never,interfaces as never)).toEqual(vectors.map(v=>v.expected).sort());
 expect(serverNetworksV1({network:"10.0.0.0/8"} as never,interfaces as never)).toEqual(["10.0.0.0/8"]);
});
