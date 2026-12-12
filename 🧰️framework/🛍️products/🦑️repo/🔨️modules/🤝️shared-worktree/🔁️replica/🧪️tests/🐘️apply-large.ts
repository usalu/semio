/** 🐘️ Contract: an entry of 32 MiB or more is applied after the small ones of its round, so one large copy never holds up the working-tree files behind it.
 * @see ../🟦️.ts `splitLargeV1` */
import {expect,test} from "bun:test";
import {APPLY_LARGE_BYTES_V1,splitLargeV1} from "../🟦️.ts";

test("the entries from the threshold on are large, the others keep their order",()=>{
 const bytes=[10,APPLY_LARGE_BYTES_V1,5,APPLY_LARGE_BYTES_V1-1,1_468_882_359,0];
 expect(splitLargeV1([0,1,2,3,4,5],bytes,APPLY_LARGE_BYTES_V1)).toEqual({small:[0,2,3,5],large:[1,4]});
 expect(splitLargeV1([],bytes,APPLY_LARGE_BYTES_V1)).toEqual({small:[],large:[]});
 expect(splitLargeV1([7],[],APPLY_LARGE_BYTES_V1)).toEqual({small:[7],large:[]});
});
