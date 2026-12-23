import {Client} from '@modelcontextprotocol/sdk/client/index.js'
import {StdioClientTransport} from '@modelcontextprotocol/sdk/client/stdio.js'
import {readFileSync, createWriteStream} from 'node:fs'
import {join, resolve} from 'node:path'

export const repoRoot = resolve(import.meta.dirname, '../../../../../../..')

/** 🚀️ How to launch the semio MCP server: the `.mcp.json` entry, or a gateway binary run directly with the same folder, catalog, scopes and operation policy. */
function launch(folder, gateway, catalog) {
  const config = JSON.parse(readFileSync(join(repoRoot, '.mcp.json'), 'utf8')).mcpServers.semio
  const value = flag => config.args[config.args.indexOf(flag) + 1]
  if (!gateway) return {command: config.command, args: config.args.map((arg, index) => config.args[index - 1] === '--folder' ? folder : arg), env: config.env ?? {}}
  const policy = resolve(repoRoot, value('--operation-policy'))
  return {
    command: resolve(repoRoot, gateway),
    args: ['stdio', '--folder', folder, '--scopes', value('--scopes'), '--operation-policy', policy, '--host-driver-policy', join(policy, '..', '🏛️host-driver-policy.json')],
    env: {SEMIO_PLUGIN_CATALOG: resolve(repoRoot, catalog ?? value('--catalog'))},
  }
}

export async function openSemio(folder, logPath, {startupMs = 900000, gateway, catalog} = {}) {
  const {command, args, env} = launch(folder, gateway, catalog)
  const transport = new StdioClientTransport({command, args, cwd: repoRoot, stderr: 'pipe', env: {...process.env, ...env, S_AGENT_BRIDGE_DIR: join(folder, 'bridge')}})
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
