/** 🏛️ Contract: only lease resources that name an absolute path become claims of the holder; the repository registry keeps the tool pins of the rust image alive.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {inUseVerdictV1} from "../../🟦️.ts";
import {inUseLeaseClaimsV1} from "../🟦️.ts";

test("only a lease resource that names a path claims it, with its holder",()=>{
 const claims=inUseLeaseClaimsV1([
  {resource:"native-fixed-image:/c/b/d",pid:7,command:"repo cargo"},
  {resource:"cache-gc-instance:main",pid:8},
  {resource:"native-image-reclaim:C:\\c\\b\\n",pid:9}
 ]);
 expect(claims).toEqual([
  {kind:"lease",target:"/c/b/d",holder:"pid 7 repo cargo"},
  {kind:"lease",target:"C:\\c\\b\\n",holder:"pid 9"}
 ]);
 expect(inUseVerdictV1("/c/b/d/m",claims)).toEqual({action:"keep",reason:"lease"});
 expect(inUseVerdictV1("/c/b/x",claims)).toEqual({action:"delete",reason:"free"});
});
