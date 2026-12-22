import {Client} from '@modelcontextprotocol/sdk/client/index.js'
import {StdioClientTransport} from '@modelcontextprotocol/sdk/client/stdio.js'
import {readFileSync, createWriteStream} from 'node:fs'
import {join, resolve} from 'node:path'

export const repoRoot = resolve(import.meta.dirname, '../../../../../../..')

export async function openSemio(folder, logPath, {startupMs = 900000} = {}) {
  const config = JSON.parse(readFileSync(join(repoRoot, '.mcp.json'), 'utf8')).mcpServers.semio
  const args = [...config.args]
  args[args.indexOf('--folder') + 1] = folder
  const transport = new StdioClientTransport({command: config.command, args, cwd: repoRoot, stderr: 'pipe', env: {...process.env, ...config.env, S_AGENT_BRIDGE_DIR: join(folder, 'bridge')}})
  const log = createWriteStream(logPath, {flags: 'a'})
  transport.stderr.pipe(log)
  const client = new Client({name: 'semio-all-editors', version: '1.0.0'})
  await client.connect(transport, {timeout: startupMs})
  const deadline = Date.now() + startupMs
  let tools = []
  while (!tools.some(tool => tool.name === 'artifact_create')) {
    if (Date.now() > deadline) throw new Error(`tool publication deadline, server ${JSON.stringify(client.getServerVersion())}`)
    ;({tools} = await client.listTools(undefined, {timeout: startupMs}))
    if (!tools.some(tool => tool.name === 'artifact_create')) await new Promise(done => setTimeout(done, 500))
  }
  return {client, tools: new Map(tools.map(tool => [tool.name, tool])), server: client.getServerVersion(), close: async () => { await client.close(); log.end() }}
}
