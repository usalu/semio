import {buildBooleanOptionV1,buildOptionV1,buildOptionsV1} from "../📥️options/🟦️.ts";
import {validatePortableTaskArgumentsV1} from "../📥️options/🛂️arguments/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🧰️ Extracts the project selectors and literal program arguments for the Original's exec request. */
export function readExecRequestV1(args:readonly string[]){
 validatePortableTaskArgumentsV1(args,1);
 const boundary=args.indexOf("--"),head=boundary<0?args:args.slice(0,boundary);
 const list=(...names:string[])=>buildOptionsV1(head,names).flatMap(value=>value.split(",").filter(Boolean));
 const command=boundary<0?[]:args.slice(boundary+1);
 const dryRun=buildBooleanOptionV1(head,"dry-run")===true||head.some(argument=>argument==="--graph"||argument.startsWith("--graph="));
 if(!dryRun&&!command[0])throw refuseBuildV1("invalid","selection.expected-repo-exec-projects-projects-command");
 return {projects:list("projects","p"),exclude:list("exclude"),args:command,dryRun};
}

/** 🎯️ Extracts the exact operand and task options after the ordinary run command. */
export function readRunRequestV1(args:readonly string[]){
 const boundary=args.indexOf("--"),head=boundary<0?args:args.slice(0,boundary);
 if(head[1]===undefined)throw refuseBuildV1("invalid","selection.expected-repo-run-project-target-configuration");
 validatePortableTaskArgumentsV1(args,2);
 return {
  task:head[1],args:boundary<0?[]:args.slice(boundary+1),configuration:buildOptionV1(head,"configuration","c"),
  excludeDependencies:buildBooleanOptionV1(head,["exclude-dependencies","exclude-task-dependencies"])??false,
 };
}

/** 🧮️ Reads the Original's exact run-many selection and literal child arguments. */
export function readRunManyRequestV1(args:readonly string[]){
 validatePortableTaskArgumentsV1(args,1);
 const boundary=args.indexOf("--"),head=boundary<0?args:args.slice(0,boundary);
 const list=(...names:string[])=>buildOptionsV1(head,names).flatMap(value=>value.split(",").filter(Boolean));
 return {
  projects:list("projects","p"),exclude:list("exclude"),targets:list("targets","target","t"),
  args:boundary<0?[]:args.slice(boundary+1),configuration:buildOptionV1(head,"configuration","c"),
  excludeDependencies:buildBooleanOptionV1(head,["exclude-dependencies","exclude-task-dependencies"])??false,
 };
}
