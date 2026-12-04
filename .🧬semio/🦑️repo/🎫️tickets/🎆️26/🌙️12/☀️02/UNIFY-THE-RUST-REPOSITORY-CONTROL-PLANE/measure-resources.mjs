/** ⏱️ Measure repository resource reads through the installed stdio protocol. */
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";
const [binary,root,...uris]=process.argv.slice(2);
const client=new Client({name:"repo-resource-check",version:"1"});
try {
    const start=performance.now();
    await client.connect(new StdioClientTransport({command:binary,args:["mcp","--repo",root],cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en"}}));
    console.log("initialize",Math.round(performance.now()-start));
    for (const uri of uris) {
        const begin=performance.now();
        try {
            const response=await client.readResource({uri},{timeout:30000});
            const data=response.contents[0];
            console.log(uri,Math.round(performance.now()-begin),Buffer.byteLength(data.text??data.blob??""),data.mimeType);
        } catch(error) {
            console.log(uri,Math.round(performance.now()-begin),error.message);
        }
    }
} finally { await client.close(); }
