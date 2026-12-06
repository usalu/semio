import assert from "node:assert/strict";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";
const binary=resolve(process.argv[2]),root=mkdtempSync("/Volumes/semio-input-proof/n/ig-");
writeFileSync(join(root,"package.json"),JSON.stringify({workspaces:[]}));writeFileSync(join(root,"📋️project.json"),"{}");mkdirSync(join(root,"src"));for(const n of ["alpha.ts","beta.ts"])writeFileSync(join(root,"src",n),"export const x=1;\n");
const env={...process.env,SEMIO_LANGUAGE:"en"};delete env.SEMIO_RUN_DIRECTORY;delete env.SEMIO_RUN_ID;
const transport=new StdioClientTransport({command:binary,args:["--repo",root,"--lang=en","mcp"],cwd:root,env,stderr:"pipe"});const client=new Client({name:"ignore-live",version:"1"});const rows=[];
async function read(label){const r=await client.readResource({uri:"repo://files/page?directory=src&limit=64"});const page=JSON.parse(r.contents[0].text);const paths=page.items.map(x=>x.path).sort();rows.push({label,paths});return paths;}
try{await client.connect(transport);assert.deepEqual(await read("absent"),["src/alpha.ts","src/beta.ts"]);writeFileSync(join(root,".gitignore"),"src/alpha.ts\n");assert.deepEqual(await read("create"),["src/beta.ts"]);writeFileSync(join(root,".gitignore"),"src/beta.ts\n");assert.deepEqual(await read("edit"),["src/alpha.ts"]);rmSync(join(root,".gitignore"));assert.deepEqual(await read("delete"),["src/alpha.ts","src/beta.ts"]);const controller=new AbortController();controller.abort();let cancelled=false;try{await client.readResource({uri:"repo://files/page?directory=src&limit=64"},{signal:controller.signal});}catch{cancelled=true;}assert.equal(cancelled,true);writeFileSync(join(root,".gitignore"),"src/alpha.ts\n");assert.deepEqual(await read("after-cancel"),["src/beta.ts"]);console.log(JSON.stringify({binary,rows}));}finally{await client.close();rmSync(root,{recursive:true,force:true});}
