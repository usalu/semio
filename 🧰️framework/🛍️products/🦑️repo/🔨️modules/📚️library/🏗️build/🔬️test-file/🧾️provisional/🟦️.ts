import {testFileResultV1,validateTestFileDocumentV1,type TestFileProvisionalCargoReceiptV1,type TestFileResultV1} from "../🟦️.ts";
import type {CargoReceiptReplyV1} from "../../../🏃️process/🦀️cargo/🚪️launcher/🧾️observation/📮️transport/🟦️.ts";

/** 🧾️ Attaches one same-invocation provisional observation to each successful actual local Cargo file. */
export async function attachProvisionalCargoReceiptsV1(result:TestFileResultV1,token:string,receipts:ReadonlyMap<string,CargoReceiptReplyV1>,publish:(reply:CargoReceiptReplyV1)=>Promise<TestFileProvisionalCargoReceiptV1>):Promise<TestFileResultV1>{
 if(result.status!=="passed"||!result.files.length||receipts.size!==result.files.length)throw Error("Complete successful Cargo result and observations required");
 const rows:TestFileResultV1["files"][number][]=[];
 for(const row of result.files){
  const receipt=receipts.get(row.file);
  if(row.mode!=="cargo"||row.status!=="passed"||row.ranOn!==undefined||row.shared===true||!row.pass||row.fail!==0||!receipt||receipt.token!==token)throw Error("Successful local same-invocation Cargo observation required");
  rows.push({...row,provisionalCargoReceipt:await publish(receipt)});
 }
 const attached=testFileResultV1(rows,result.seconds,result.bail),problems=validateTestFileDocumentV1("Result",attached);
 if(problems.length)throw Error("Invalid provisional Cargo result: "+problems.slice(0,3).join("; "));
 return attached;
}
