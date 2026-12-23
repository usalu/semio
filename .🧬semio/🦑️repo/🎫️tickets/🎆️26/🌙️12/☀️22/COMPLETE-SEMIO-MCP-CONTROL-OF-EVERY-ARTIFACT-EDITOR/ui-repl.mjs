/** 🕹️ Keeps one gateway open on SEMIO_LIVE_FOLDER and forwards `POST {name, arguments}` on 127.0.0.1:6189 to it: node ui-repl.mjs */
import { createServer } from 'node:http'
import { join } from 'node:path'
import { openSemio } from './mcp-client.mjs'

const folder = process.env.SEMIO_LIVE_FOLDER
const { client } = await openSemio(folder, join(folder, 'gateway.log'), { gateway: process.env.SEMIO_GATEWAY })
createServer(async (request, response) => {
  let body = ''
  for await (const chunk of request) body += chunk
  try {
    const call = JSON.parse(body)
    const answer = call.name === 'tools' ? await client.listTools() : await client.callTool(call)
    response.end(JSON.stringify(answer.structuredContent ?? answer))
  } catch (error) { response.end(JSON.stringify({ thrown: String(error?.message ?? error) })) }
}).listen(6189, '127.0.0.1', () => console.log('ready'))
