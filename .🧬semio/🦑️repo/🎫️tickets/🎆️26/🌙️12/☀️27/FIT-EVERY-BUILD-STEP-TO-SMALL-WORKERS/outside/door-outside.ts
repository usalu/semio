/** 🚶️ The front door's side of waiting outside: it replaces itself (same process, so the caller, the terminal and every signal stay) with the small program, and watches the grant it comes back with until the command has taken it over.
 * @see ./📜️script.ts the small program
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🟦️.ts the rules */
import {readFileSync,rmSync} from "node:fs";
import {fileURLToPath} from "node:url";
import policy from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🔣️.json" with {type:"json"};

type EnvironmentV1=Readonly<Record<string,string|undefined>>;
/** 🔌️ What the door needs from its process to replace itself. */
export type DoorOutsidePortsV1=Readonly<{execve?:(file:string,args:readonly string[],environment:Record<string,string>)=>void;execPath:string;execArgv:readonly string[];script:string}>;
const ownPorts=():DoorOutsidePortsV1=>{const execve=(process as {execve?:(file:string,args:readonly string[],environment:Record<string,string>)=>void}).execve;return{...execve===undefined?{}:{execve:execve.bind(process)},execPath:process.execPath,execArgv:process.execArgv,script:process.argv[1]!};};

/** 🖥️ Whether a front door of this platform can replace itself; where it cannot (Windows), a command waits in place as before. */
export const canStandOutsideV1=():boolean=>typeof (process as {execve?:unknown}).execve==="function";

/** 🚶️ Goes outside when the replacement environment carries a ticket and never returns then. Without a ticket, or when the replacement fails, it answers the environment to go on with: the ticket is gone from it, and the switch keeps the command from leaving a second time. */
export function standOutsideV1(argv:readonly string[],environment:EnvironmentV1,ports:DoorOutsidePortsV1=ownPorts()):EnvironmentV1{
 if(environment[policy.ticketEnvironment]===undefined)return environment;
 const defined=Object.fromEntries(Object.entries(environment).filter((row):row is [string,string]=>row[1]!==undefined));
 try{ports.execve?.(ports.execPath,[ports.execPath,...ports.execArgv,fileURLToPath(new URL("./📜️script.ts",import.meta.url)),JSON.stringify(ports.execArgv),ports.script,...argv],defined);}catch{}
 const{[policy.ticketEnvironment]:_,...rest}=environment;
 return{...rest,[policy.switchEnvironment]:"off"};
}

/** ⌛️ Gives the grant back that this process brought from outside and the command never took over: after the time an offer is valid, and at the latest when this process ends. A grant that was taken over carries no offer any more and is left alone. */
export function watchHostQueueOfferV1(environment:Record<string,string|undefined>=process.env,pid:number=process.pid):()=>void{
 const path=environment[policy.offerEnvironment];delete environment[policy.offerEnvironment];
 if(path===undefined)return()=>undefined;
 const settle=()=>{clearTimeout(timer);process.removeListener("exit",settle);try{const row=JSON.parse(readFileSync(path,"utf8")) as {pid?:unknown;handover?:unknown};if(row.pid===pid&&row.handover!==undefined)rmSync(path,{force:true});}catch{}};
 const timer=setTimeout(settle,policy.offerMilliseconds);timer.unref();process.once("exit",settle);
 return settle;
}
