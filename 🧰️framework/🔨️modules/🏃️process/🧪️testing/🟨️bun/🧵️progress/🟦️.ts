import {writeFileSync} from "node:fs";
import declaration from "./🔣️.json" with {type:"json"};

/** 🧵️ The environment variable that names the file in which a test run keeps the name of the test it is running.
 * @see ./🔣️.json */
export const TEST_PROGRESS_VARIABLE_V1:string=declaration.variable;

/** 🪝️ The lifecycle hooks of the test runtime this reporter needs: a hook before and after every test, and the full name of the running test. */
export type TestProgressHooksV1=Readonly<{beforeEach:(hook:()=>void)=>void;afterEach:(hook:()=>void)=>void;current:()=>string|undefined}>;

/** 📍️ Makes a test run report its progress: the file is created empty when the run starts (so a watcher sees the run is admitted and running), holds the full name of the running test from the start of each test and is emptied when the test ends. A hang then names its test; without a file nothing is installed. A write that fails never fails a test. Returns whether it installed. */
export function installTestProgressV1(file:string|undefined,hooks:TestProgressHooksV1):boolean{
 if(file===undefined||file==="")return false;
 const write=(text:string):void=>{try{writeFileSync(file,text);}catch{}};
 write("");
 hooks.beforeEach(()=>{write((hooks.current()??"").replaceAll("\n"," ").slice(0,512));});
 hooks.afterEach(()=>{write("");});
 return true;
}
