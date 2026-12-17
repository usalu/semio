/** 🔀️ Runs the repository replica merge on immutable archived byte triples. */
import {mergeTextV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔀️merge/🟦️.ts';
const cases=JSON.parse(await Bun.stdin.text());
const result=cases.map((row:any)=>{const merge=mergeTextV1(Buffer.from(row.base,"base64"),Buffer.from(row.held,"base64"),Buffer.from(row.peer,"base64"));return {name:row.name,clean:merge.clean,...(merge.clean?{merged:Buffer.from(merge.merged).toString("base64")}:{reason:merge.reason})};});
console.log("MERGE_RESULT "+JSON.stringify(result));
