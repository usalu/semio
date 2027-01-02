import {expect,test} from "bun:test";
import {mountedImageStorageOperationsV1} from "../../../🔌️backends/🍎️mounted-image/🟦️.ts";
import {resumePersistentNativeFundedChildV1,requirePersistentNativeFundedRetirementCompletionV1,finishPersistentNativeFundedChildV1} from "../🟦️.ts";

test("mounted funded continuation routes only to its private owner",()=>{
 expect(mountedImageStorageOperationsV1.resumeFundedChild).toBe(resumePersistentNativeFundedChildV1);
 expect(mountedImageStorageOperationsV1.requireFundedRetirementCompletion).toBe(requirePersistentNativeFundedRetirementCompletionV1);
 expect(mountedImageStorageOperationsV1.finishFundedChild).toBe(finishPersistentNativeFundedChildV1);
});
