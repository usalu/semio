import {matchFlowContentReceiptV1,type FlowContentReceiptV1} from "./flow-content-proof";

/** 🧾️ Requires exactly one bounded receipt from each successful owned command. */
export function flowReceiptFromOutputV1(output:string):FlowContentReceiptV1{
 const rows=output.split(/\r?\n/).filter(line=>line.startsWith("FLOW_CONTENT_RECEIPT "));
 if(rows.length!==1||rows[0].length>1_000_000)throw Error("Exactly one bounded Flow content receipt required");
 const value=JSON.parse(rows[0].slice("FLOW_CONTENT_RECEIPT ".length));
 matchFlowContentReceiptV1(value,value);return value;
}

/** 🔗️ Accepts only equal canonical content receipts from both completed commands. */
export function reconcileFlowReceiptOutputsV1(producer:string,acceptance:string):FlowContentReceiptV1{
 const first=flowReceiptFromOutputV1(producer),second=flowReceiptFromOutputV1(acceptance);
 if(!matchFlowContentReceiptV1(first,second))throw Error("Flow producer and held acceptance content differ");
 return first;
}
