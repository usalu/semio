import type {Stats} from "node:fs";
import {lstat} from "node:fs/promises";

/** 📏️ What one file fact read answers: the facts, or the error that kept them back. */
export type LstatAnswerV1=Stats|Error;

/** ⚡️ Reads the file facts of many paths with at most `concurrency` requests in flight, so a directory of thousands of entries costs a few round trips of the volume instead of one per entry. A path that cannot be read answers its error at its own position and never stops the others; the answers keep the order of the paths, so the caller folds them deterministically. */
export async function lstatEachV1(paths:readonly string[],concurrency:number):Promise<readonly LstatAnswerV1[]>{
 const answers=new Array<LstatAnswerV1>(paths.length),width=Math.max(1,Math.floor(concurrency));
 for(let from=0;from<paths.length;from+=width)await Promise.all(paths.slice(from,from+width).map((path,offset)=>lstat(path).then(info=>{answers[from+offset]=info;},error=>{answers[from+offset]=error as Error;})));
 return answers;
}
