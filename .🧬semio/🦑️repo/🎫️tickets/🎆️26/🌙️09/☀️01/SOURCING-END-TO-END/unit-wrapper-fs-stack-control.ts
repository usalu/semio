import {appendFileSync,copyFileSync,openSync,readFileSync,writeFileSync} from "node:fs";
const [operation,path]=process.argv.slice(2);
if(operation==="read") readFileSync(path);
if(operation==="open") openSync(path,"r");
if(operation==="append") appendFileSync(path,"1");
if(operation==="write") writeFileSync(path,"1");
if(operation==="copy") copyFileSync(path,path+".copy");
