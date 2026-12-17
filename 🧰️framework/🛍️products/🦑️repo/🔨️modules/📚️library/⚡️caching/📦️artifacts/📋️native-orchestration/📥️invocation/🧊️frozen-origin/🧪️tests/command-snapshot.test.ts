import {expect,test} from "bun:test";
import {readFileSync,realpathSync} from "node:fs";
import {snapshotReceiptOfV1} from "../../../../../../🏗️build/📸️snapshot/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../🏗️build/📥️caller/🟦️.ts";
import {frozenOriginOfV1} from "../🟦️.ts";

test.skipIf(snapshotReceiptOfV1(process.env)===undefined)("the actual command snapshot issues its original checkout into build authority",()=>{
 const receipt=snapshotReceiptOfV1(process.env);expect(receipt).toBeDefined();
 const held=receipt!,file=process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT!;
 expect(JSON.parse(readFileSync(file,"utf8")).digest).toBe(process.env.SEMIO_SOURCE_SNAPSHOT);
 expect(realpathSync(held.snapshotRoot)).not.toBe(realpathSync(held.liveRoot));
 expect(frozenOriginOfV1(held.snapshotRoot,process.env)).toBe(held.liveRoot);
 const authority=createNativeBuildCallerCapabilitiesV1(held.snapshotRoot,["test-file","fixture.ts"],"semio",process.env);
 expect(authority.workspaceRoot).toBe(held.snapshotRoot);expect(authority.originalRoot).toBe(held.liveRoot);
});
