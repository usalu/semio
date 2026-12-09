import type {Stats} from "node:fs";
import {lstat} from "node:fs/promises";

/** 🐌️ What one `lstat` answered: the stats, or the error (`ENOENT` and the like stay values, never throws). */
export type StatResultV1=Stats|NodeJS.ErrnoException;

/** 🔌️ The asynchronous filesystem call and the clock of a stat budget; tests replace them with a slow filesystem. */
export type StatBudgetOptionsV1=Readonly<{lstat?:(path:string)=>Promise<Stats>;now?:()=>number;minimumChunk?:number;maximumChunk?:number}>;

/** 🔍️ Whether a result is stats and not an error. */
export const isStatsV1=(result:StatResultV1):result is Stats=>!(result instanceof Error);

/** 🐌️ Reads `lstat` for a slice of paths without ever touching the filesystem on the event loop thread: every stat is an asynchronous call on the libuv pool, so a filesystem that waits for page-ins (memory pressure, a network share, a virus scanner) stalls pool threads and never the loop, which keeps serving timers, heartbeats and incoming applies. The width of a chunk follows the measured wall time per path (a moving average that already includes the pool parallelism), so a slice of `budgetMilliseconds` holds as many paths as fit and never fewer than `minimumChunk`. `many` stats the paths chunk by chunk and stops between chunks when the signal aborts, so a shutdown never waits for the rest of a scan.
 * @see ../../../../🔨️modules/🤝️shared-worktree/🛡️resilience/⏳️yielding/🟦️.ts */
export class StatBudgetV1{
 private readonly stat:(path:string)=>Promise<Stats>;
 private readonly now:()=>number;
 private readonly least:number;
 private readonly most:number;
 private average=0.01;
 /** 🧮️ The moving average of wall milliseconds per path, and how many paths were stated in all. */
 mode():Readonly<{averageMs:number;stated:number}>{return {averageMs:this.average,stated:this.total};}
 private total=0;
 constructor(options:StatBudgetOptionsV1={}){
  this.stat=options.lstat??(path=>lstat(path));
  this.now=options.now??(()=>performance.now());
  this.least=options.minimumChunk??16;this.most=options.maximumChunk??512;
 }
 /** 📏️ How many paths to take for the next slice of `budgetMilliseconds`. */
 chunk(budgetMilliseconds:number):number{
  return Math.max(this.least,Math.min(this.most,Math.floor(budgetMilliseconds/Math.max(this.average,0.002))));
 }
 /** 📡️ Stats every path, in order, in chunks of at most `maximumChunk`; throws the abort reason of `signal` between chunks. */
 async many(paths:readonly string[],signal?:AbortSignal):Promise<StatResultV1[]>{
  const results:StatResultV1[]=[];
  for(let from=0;from<paths.length;from+=this.most){
   signal?.throwIfAborted();
   const slice=paths.slice(from,from+this.most),started=this.now();
   results.push(...await Promise.all(slice.map(path=>this.stat(path).catch((error:unknown)=>error as NodeJS.ErrnoException))));
   this.average=this.average*0.5+(this.now()-started)/slice.length*0.5;
   this.total+=slice.length;
  }
  signal?.throwIfAborted();
  return results;
 }
}
