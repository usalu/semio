import {resolve} from "node:path";
import {completeCargoPreparationObservationV1} from "@semio-tech/process/native-build";
import {prepareStdioCatalogDefinition,prepareStdioComposition} from "../🟦️.ts";

/** 🎯️ Selects the closed Stdio composition preparation commands. */
export function stdioPreparationCommandV1(segments:readonly string[]):"prepare"|"prepare-catalog-definition"|"prepare-owner"|undefined{return segments.length===2&&segments[0]==="prepare-owner"&&/^[a-z][a-z0-9-]*$/u.test(segments[1]!)?"prepare-owner":segments.length===1&&(segments[0]==="prepare"||segments[0]==="prepare-catalog-definition")?segments[0]:undefined;}
/** 🏗️ Runs the authored preparation and publishes its tracked observation. The catalog definition prepares the composition it validates first: its Cargo dependents run it before any `prepare` recipe in a closure that never reaches one, and the generated composition is ignored by version control. */
export function runStdioPreparationV1(segments:readonly string[],workspace:string,packageRoot:string):boolean{
 const command=stdioPreparationCommandV1(segments);if(command===undefined)return false;const selected=command==="prepare-owner"?segments[1]:undefined;const root=resolve(packageRoot,"../..");
 if(command==="prepare-catalog-definition"){prepareStdioComposition(workspace,root,undefined,"stdio-cad");const result=prepareStdioCatalogDefinition(workspace,root,{validateComposition:true});console.log("stdio catalog definition: definitions="+result.definitions+" receipts="+result.receipts+" bytes="+result.bytes);}
 else{const result=prepareStdioComposition(workspace,root,selected,command==="prepare"?"stdio-cad":undefined);console.log("stdio composition: contributions="+result.contributions+" apps="+result.apps+" receipts="+result.receipts);}
 completeCargoPreparationObservationV1();return true;
}
