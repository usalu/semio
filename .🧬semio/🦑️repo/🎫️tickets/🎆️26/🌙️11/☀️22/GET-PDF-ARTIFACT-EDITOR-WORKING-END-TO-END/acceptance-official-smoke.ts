import {readFile} from "node:fs/promises";
import {isDeepStrictEqual} from "node:util";
import {verifyManagedPdfProductV1} from "./acceptance-cut.ts";
const cut="72450b1587ebd6b4fb2faedaede0025a206aab1460093566971ca4b26f7209ea",root=process.cwd(),module=root+"/.cache/b/p/m/c/"+cut+"/browser/prototype/modules/📘️stdio-pdf",source="/Users/ueli/.lv/o/3f08/c/72450b1587eb",proof=JSON.parse(await readFile(new URL("./🗑️generated/official-fresh-20261212T234741986Z-92411-ms3xnq-proof.json",import.meta.url),"utf8"));
const product=await verifyManagedPdfProductV1(root+"/.cache/b/p/m",module,source,root);
if(product.cut!==cut||!isDeepStrictEqual(product.fingerprint,proof.files)||!isDeepStrictEqual(product.group,proof.group)||!isDeepStrictEqual(product.component,proof.receipt))throw Error("Official PDF proof differs from verified product");
console.log("Official grouped PDF product and proof verified");
