import {expect,test} from "bun:test";
import rows from "./replica-spelling-rank-dec13.json" with {type:"json"};
import {outranksV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚖️clash/🟦️.ts";

test("replica structural rivals rank NFC names ahead of decomposed names and then newer clocks",()=>{
 for(const {path,hlc,other,wins} of rows)expect(outranksV1({path,hlc},other)).toBe(wins);
});
