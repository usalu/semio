/** 🧊️ Masks verified macOS dependency links only in the private Linux checkout overlay. */
import {lstatSync, readFileSync, readlinkSync, realpathSync, unlinkSync} from "node:fs";
import {isAbsolute, join, relative, resolve} from "node:path";

const root=realpathSync(process.argv[2]),host=process.argv[3];
if(!isAbsolute(host)||resolve(host)!==host||root===host)throw Error("Private guest checkout required");
const prefix=host+"/.cache/b/d/m/j/";
const {workspaces}=JSON.parse(readFileSync(join(root,"package.json"),"utf8"));
if(!Array.isArray(workspaces)||workspaces.length>4096||new Set(workspaces).size!==workspaces.length)throw Error("Bounded guest workspace roster required");
for(const path of workspaces){
 if(typeof path!=="string"||path.split("/").some(part=>!part||part==="."||part==="..")||/[\\*?\[\]{}]/u.test(path))throw Error("Literal guest workspace path required");
}

const masked=[];
for(const [index,workspace] of [".",...workspaces].entries()){
 const directory=join(root,workspace),path=join(directory,"node_modules");
 if(path.length>256)throw Error("Bounded guest workspace path required");
 if(!lstatSync(path,{throwIfNoEntry:false})?.isSymbolicLink())continue;
 const target=readlinkSync(path);
 if(!target.startsWith(prefix))continue;
 const [generation,...tail]=target.slice(prefix.length).split("/");
 const expected=index===0?"node_modules":"w/"+(index-1)+"/node_modules";
 if(!/^[a-f0-9]{20}$/.test(generation)||tail.join("/")!==expected)continue;
 if(realpathSync(directory)!==directory||readlinkSync(path)!==target)throw Error("Guest dependency link changed during masking");
 unlinkSync(path);
 masked.push(relative(root,path));
}
console.log(JSON.stringify(masked));
