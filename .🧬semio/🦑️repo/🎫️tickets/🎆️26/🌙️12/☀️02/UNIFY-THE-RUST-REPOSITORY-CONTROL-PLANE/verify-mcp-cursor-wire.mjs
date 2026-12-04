import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {z} from "zod";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";
import {PaginatedRequestParamsSchema} from "@modelcontextprotocol/sdk/types.js";

export async function cursorResults(client,root){
    const fixture=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🧫️fixtures/pagination.json");
    const {cursorTypes}=JSON.parse(readFileSync(fixture,"utf8"));
    const results=[];
    for(const method of ["tools/list","resources/list","resources/templates/list","prompts/list","tasks/list"]){
        for(const {params,accepted} of cursorTypes){
            assert.equal(PaginatedRequestParamsSchema.safeParse(params).success,accepted);
            let code=0;
            try{
                await client.request({method,params},z.object({}),{timeout:10000});
            }catch(error){
                if(typeof error.code!=="number")throw error;
                code=error.code;
            }
            results.push({method,params,expected:accepted?0:-32602,code});
        }
    }
    return results;
}

if(import.meta.main){
    const [command,root,...args]=process.argv.slice(2);
    const client=new Client({name:"repo-pagination",version:"1"});
    try{
        await client.connect(new StdioClientTransport({command,args:args.length?args:["mcp","--repo",root],cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en"}}));
        console.log(JSON.stringify(await cursorResults(client,root)));
    }finally{await client.close();}
}
