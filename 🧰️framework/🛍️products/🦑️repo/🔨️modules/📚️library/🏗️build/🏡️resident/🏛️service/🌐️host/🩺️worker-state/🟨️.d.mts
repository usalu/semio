/** 🕐️ The CPU milliseconds a `ps` time column spells, or `undefined`. */
export function parseCpuTimeV1(text:string):number|undefined;
/** 🌳️ Whether `root` lives and the CPU milliseconds of it and its descendants from a `ps -A -o pid=,ppid=,time=` table. */
export function workerTreeOfTableV1(table:string,root:number):Readonly<{alive:boolean;cpuMs?:number}>;
/** 🔬️ Facts about the slice worker from its last slice report. */
export function probeSliceWorkerV1(report:unknown,table?:()=>string|undefined):Readonly<{pid:number;phase?:string;alive?:boolean;cpuMs?:number}>|undefined;
export type WorkerClockV1=Readonly<{cpuMs:number;changedAtMs:number;samples:number}>;
export type WorkerStateV1=Readonly<{state:"waiting"|"computing"|"hanging"|"dead"|"unknown";clock?:WorkerClockV1;pid?:number;phase?:string;cpuMs?:number;stillMs?:number}>;
/** 🧮️ What is known about a quiet slice worker, never more. */
export function workerStateV1(input:Readonly<{reservation?:Readonly<{granted?:number;wait?:unknown}>;facts?:Readonly<{pid?:number;phase?:string;alive?:boolean;cpuMs?:number}>;clock?:WorkerClockV1;nowMs:number;hangMilliseconds:number}>):WorkerStateV1;
/** 📣️ The notice a worker state sends with the progress line. */
export function workerNoticeOfStateV1(state:WorkerStateV1,quietSeconds:number):Readonly<{key:string;used:number;budget:number;limit:number;pid:number;phase:string;cpu:number;still:number}>;
