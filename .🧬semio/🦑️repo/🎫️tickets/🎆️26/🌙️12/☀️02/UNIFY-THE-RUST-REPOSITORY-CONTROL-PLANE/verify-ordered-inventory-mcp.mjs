import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import assert from "node:assert/strict";
import {dirname,join,resolve} from "node:path";
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
const [binary,tag,ticket,fixture]=process.argv.slice(2);
const actor=resolve(binary),g=join(ticket,"🗑️generated"),root=mkdtempSync(join(g,"ord-"));
const spec=JSON.parse(readFileSync(fixture)), rows=[];
try {
  mkdirSync(join(root,".🧬semio/🦑️repo"),{recursive:true});
  writeFileSync(join(root,"package.json"),'{"workspaces":[]}');
  writeFileSync(join(root,"📋️project.json"),"{}");
  writeFileSync(join(root,".gitignore"),spec.ignore.join("\n"));
  for(const name of spec.files){ const p=join(root,name); mkdirSync(dirname(p),{recursive:true}); writeFileSync(p,""); }
  for(const lang of ["en","de"]){
    const client=new Client({name:"inventory-proof",version:"1"});
    try {
      await client.connect(new StdioClientTransport({command:actor,args:["--lang="+lang,"mcp","--repo",root],cwd:root,env:{...process.env,SEMIO_LANGUAGE:lang}}));
      const paths=[],seen=new Set();let cursor;
      do {
        const uri="repo://files/page?limit=1"+(cursor?"&cursor="+encodeURIComponent(cursor):"");
        const response=await client.readResource({uri});
        const page=JSON.parse(response.contents[0].text);
        for(const item of page.items)paths.push(item.path);
        cursor=page.nextCursor;
        assert.ok(!cursor||!seen.has(cursor));seen.add(cursor);assert.ok(seen.size<=spec.files.length+1);
      }while(cursor);
      rows.push({lang,paths});
    }finally{await client.close();}
  }
  writeFileSync(join(g,"routes","mcp-ordered-inventory-"+tag+".json"),JSON.stringify({sha256:createHash("sha256").update(readFileSync(actor)).digest("hex"),rows},null,2));
  for (const {paths} of rows) assert.deepEqual(paths,tag==="baseline"?["plain.rs"]:spec.visible);
  console.log(rows);
}finally{rmSync(root,{recursive:true,force:true});}
