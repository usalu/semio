import producers from "./🔣️.json" with {type:"json"};
import {refuseProducedOutputV1,type ProducedOutputTextKeyV1} from "./📖️texts/🟦️.ts";
import type {RepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";

/** 🏷️ The outputs whose producing target is declared once in {@link ./🔣️.json}. */
export type ProducedOutputIdV1=keyof typeof producers.producers;

/** 🧾️ The owned target that produces one output. */
export const producerOfV1=(id:ProducedOutputIdV1):string=>producers.producers[id];

/** 🚨️ Refuses a missing output of the declared producers, naming the path and the producing target. */
export const missingProducedOutputV1=(id:ProducedOutputIdV1,path:string):RepoErrorV1=>refuseProducedOutputV1("missing",id,{path,producer:producerOfV1(id)});

/** 🚨️ Refuses a stale shard worker, naming the path and the producing target. */
export const staleShardWorkerV1=(path:string):RepoErrorV1=>refuseProducedOutputV1("stale","shard-worker.stale",{path,producer:producerOfV1("shard-worker")});

/** 🚨️ Refuses missing wasm bindings of one engine, naming the files, the directory and the engine's own `wasm` target. */
export const missingEngineBindingsV1=(path:string,files:readonly string[],producer:string):RepoErrorV1=>refuseProducedOutputV1("missing","engine-bindings",{path,file:files.join(", "),producer});

/** 🔎️ The files of `files` that do not exist under `directory`, judged by the injected `exists`. */
export const missingFilesV1=(directory:string,files:readonly string[],exists:(path:string)=>boolean):readonly string[]=>files.filter(file=>!exists(directory+"/"+file));

/** 🧬️ The wasm producer script an engine's project declares: the `repo <script> wasm` command of its `wasm` target, resolved against the target's `cwd` (`{projectRoot}` means the engine root). `undefined` when no producer is declared. */
export function engineWasmProducerScriptV1(project:unknown,engineRoot:string):string|undefined{
 const target=(project as {targets?:{wasm?:{options?:{command?:unknown;cwd?:unknown}}}}|null)?.targets?.wasm?.options;
 if(typeof target?.command!=="string")return undefined;
 const match=/^repo\s+"?([^"\s]+)"?\s+wasm$/u.exec(target.command);
 if(!match)return undefined;
 const base=target.cwd===undefined||target.cwd==="{projectRoot}"?engineRoot:String(target.cwd);
 const parts=base.split("/").filter(Boolean);
 for(const part of match[1]!.split("/")){if(part===".")continue;if(part==="..")parts.pop();else parts.push(part);}
 return parts.join("/");
}

/** 🚨️ Refuses an engine without a declared wasm producer. */
export const undeclaredEngineProducerV1=(path:string):RepoErrorV1=>refuseProducedOutputV1("invalid","engine-producer",{path});

export type {ProducedOutputTextKeyV1};
