import assert from "node:assert/strict";
import { withCheckoutSnapshotV1, withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { proveFinalRowsV1, publicationPhysicalHashV1 } from "./o1-final-proof";

type Scope=Readonly<{files:readonly Readonly<{path:string;sha:string}>[];deletes:readonly string[]}>;

/** 📸️ Holds a verified scoped checkout of all present and absent release paths. */
export async function withCorePublicationSnapshotV1<T>(workspace:string,scope:Scope,signal:AbortSignal,body:(digest:string)=>Promise<T>){
 const files=scope.files.map(row=>row.path);
 const closure=[...files,...scope.deletes];
 assert(closure.length>0&&new Set(closure).size===closure.length);
 const entries=[...new Set(closure.map(path=>path.split("/")[0]!))];
 const prove=(root:string)=>proveFinalRowsV1(scope.files,scope.deletes,path=>publicationPhysicalHashV1(root,path));
 await prove(workspace);
 return withCheckoutSnapshotV1({workspace,entries,closure,settle:false,omitGeneratedOutputs:true,readOnly:true,signal},async snapshot=>
  withVerifiedCheckoutSnapshotV1({workspace,digest:snapshot.digest,signal,immutableFiles:true},async held=>{
   assert.equal(held.root,snapshot.root);
   await held.requireFiles(files);
   await prove(held.root);
   await prove(workspace);
   signal.throwIfAborted();
   return body(snapshot.digest);
  }),
 );
}
