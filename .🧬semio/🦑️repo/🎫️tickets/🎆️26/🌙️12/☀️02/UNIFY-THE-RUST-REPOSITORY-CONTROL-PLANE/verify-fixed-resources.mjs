/** 🗂️ Check the complete metadata resources against the independent Go process. */
import assert from "node:assert/strict";
import {mkdirSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";
const root=mkdtempSync(join(import.meta.dirname,"🗑️generated","inventory-"));
for(const name of ["a/nested/item.rs","a/help.py","a-file.ts","b/c.cs","c/unused.txt"]){
    const path=join(root,name);
    mkdirSync(path.slice(0,path.lastIndexOf("/")),{recursive:true});
    writeFileSync(path,"fixture\n");
}
writeFileSync(join(root,"package.json"),'{"workspaces":[]}');
writeFileSync(join(root,"📋️project.json"),"{}");
try {
    const expected=new Map();
    for(const binary of process.argv.slice(2)){
        const client=new Client({name:"fixed-inventory",version:"1"});
        try {
            await client.connect(new StdioClientTransport({command:binary,args:["mcp","--repo",root],cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root}}));
            for(const collection of ["files","folders"]){
                const result=await client.readResource({uri:"repo://"+collection});
                const value=JSON.parse(result.contents[0].text);
                const rows=value.repo[collection];
                console.log(collection,rows.length,JSON.stringify(rows[0]));
                assert.equal(rows.length,collection==="files"?4:3);
                if(expected.has(collection))assert.deepEqual(value,expected.get(collection));else expected.set(collection,value);
            }
        }finally{await client.close();}
    }
    const bulk=join(root,"bulk");
    mkdirSync(bulk);
    for(let i=0;i<3500;i++)writeFileSync(join(bulk,"large-"+String(i).padStart(4,"0")+"-".repeat(90)+".rs"),"value");
    for(const binary of process.argv.slice(2)){
        const client=new Client({name:"bounded-inventory",version:"1"});
        try {
            await client.connect(new StdioClientTransport({command:binary,args:["mcp","--repo",root],cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root}}));
            await assert.rejects(client.readResource({uri:"repo://files"}),error=>error.code===-32001 && error.message.includes("repo://files/page"));
            const page=await client.readResource({uri:"repo://files/page?directory=bulk&limit=1"});
            assert.equal(JSON.parse(page.contents[0].text).items.length,1);
            console.log("oversized collection and bounded continuation passed");
        }finally{await client.close();}
    }
}finally{rmSync(root,{recursive:true});}
