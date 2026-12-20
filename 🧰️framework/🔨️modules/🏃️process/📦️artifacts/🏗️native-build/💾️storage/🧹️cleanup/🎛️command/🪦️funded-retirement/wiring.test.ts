import {expect,test} from "bun:test";
import {mountedImageStorageOperationsV1} from "../../../🔌️backends/🍎️mounted-image/🟦️.ts";
import {resumePersistentNativeFundedChildV1,requirePersistentNativeFundedRetirementCompletionV1,finishPersistentNativeFundedChildV1} from "../🟦️.ts";

test("mounted funded continuation routes only to its private owner",()=>{
 expect(mountedImageStorageOperationsV1.resumeFundedChildRetirement).toBe(resumePersistentNativeFundedChildV1);
 expect(mountedImageStorageOperationsV1.requireFundedChildRetirementCompletion).toBe(requirePersistentNativeFundedRetirementCompletionV1);
 expect(mountedImageStorageOperationsV1.finishFundedChildRetirement).toBe(finishPersistentNativeFundedChildV1);
});
