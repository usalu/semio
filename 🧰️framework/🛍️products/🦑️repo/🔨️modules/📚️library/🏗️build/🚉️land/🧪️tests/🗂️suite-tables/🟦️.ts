/** 🗂️ The suite tables of a small landing tree: the affected selection reads them, and a tree without one has a selection that fails, which leaves the tests gate unverified. */
import {mkdirSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {readTestFilePolicyV1} from "../../../🔬️test-file/🟦️.ts";

/** ✍️ Writes every declared suite table, empty, below `root`; answers the top folders an overlay of the tree links. */
export const landEmptySuiteTablesV1=(root:string):readonly string[]=>[...new Set(readTestFilePolicyV1().tables.map(({table})=>{mkdirSync(dirname(join(root,table)),{recursive:true});writeFileSync(join(root,table),JSON.stringify({version:1,suites:[{id:"none",budgetMs:15000,typecheck:"none",files:["none.ts"]}],codeSuites:[],helpers:[]}));return table.split("/")[0]!;}))];
