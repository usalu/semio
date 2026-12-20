import {Client} from '@modelcontextprotocol/sdk/client/index.js'
import {StdioClientTransport} from '@modelcontextprotocol/sdk/client/stdio.js'
import {ToolListChangedNotificationSchema} from '@modelcontextprotocol/sdk/types.js'
import {readFileSync,mkdtempSync} from 'node:fs'
import {join} from 'node:path'
import assert from 'node:assert/strict'
const config=JSON.parse(readFileSync('.mcp.json')).mcpServers.semio
const folder=mkdtempSync(join(import.meta.dirname,'🗑️generated','sdk-locale-'))
const args=[...config.args];args[args.indexOf('--folder')+1]=folder
const client=new Client({name:'semio-prompt-locales',version:'1'})
const ready=Promise.withResolvers();client.setNotificationHandler(ToolListChangedNotificationSchema,()=>ready.resolve())
const transport=new StdioClientTransport({command:config.command,args,env:{...config.env,S_AGENT_BRIDGE_DIR:join(folder,'bridge')}})
try{
 await client.connect(transport)
 if(!(await client.listTools()).tools.length){const timer=setTimeout(()=>ready.reject(Error('native publication timeout')),120000);try{await ready.promise}finally{clearTimeout(timer)}}
 const {prompts}=await client.listPrompts();assert.equal(prompts.length,5)
 for(const {name} of prompts){const en=await client.getPrompt({name,arguments:{locale:'en'}}),de=await client.getPrompt({name,arguments:{locale:'de'}});assert.ok(en.messages.length&&de.messages.length,name);assert.notDeepEqual(en.messages,de.messages,name);console.log('localized',name)}
}finally{await client.close()}
