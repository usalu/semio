// 🔌️ A minimal MCP client over stdio (newline-delimited JSON-RPC) for the ticket's scripts, without third-party packages: the calls of the MCP SDK client they use.
import {spawn} from 'node:child_process'
import {PassThrough} from 'node:stream'
import {createInterface} from 'node:readline'

export class StdioClientTransport {
  constructor(server) {
    this.server = server
    this.stderr = new PassThrough()
  }
  start(receive, closed) {
    const {command, args, cwd, env} = this.server
    this.process = spawn(command, args, {cwd, env, stdio: ['pipe', 'pipe', 'pipe']})
    this.process.stderr.pipe(this.stderr)
    this.process.stdin.on('error', () => {})
    this.process.on('error', error => closed(error.message))
    this.exited = new Promise(done => this.process.on('close', code => { closed(`the server exited with ${code}`); done() }))
    createInterface({input: this.process.stdout}).on('line', line => { try { receive(JSON.parse(line)) } catch {} })
  }
  send(message) {
    this.process.stdin.write(`${JSON.stringify({jsonrpc: '2.0', ...message})}\n`)
  }
  async close() {
    this.process.stdin.end()
    const kill = setTimeout(() => this.process.kill('SIGKILL'), 2000)
    await this.exited
    clearTimeout(kill)
  }
}

export class Client {
  constructor(info, {capabilities = {}, requests = {}} = {}) {
    this.info = info
    this.capabilities = capabilities
    this.requests = requests
    this.pending = new Map()
    this.handlers = new Map()
    this.next = 0
  }
  async connect(transport, {timeout} = {}) {
    this.transport = transport
    transport.start(message => this.receive(message), reason => {
      for (const {fail} of this.pending.values()) fail(new Error(reason))
    })
    this.server = await this.request('initialize', {protocolVersion: '2025-06-18', capabilities: this.capabilities, clientInfo: this.info}, {timeout})
    this.notification({method: 'notifications/initialized'})
  }
  receive({id, method, params, result, error}) {
    if (method && id !== undefined) {
      if (method === 'ping') return this.transport.send({id, result: {}})
      if (!this.requests[method]) return this.transport.send({id, error: {code: -32601, message: 'Method not found'}})
      return void Promise.resolve(this.requests[method](params)).then(result => result === undefined || this.transport.send({id, result}))
    }
    if (method) return this.handlers.get(method)?.({method, params})
    const waiting = this.pending.get(id)
    if (error) waiting?.fail(Object.assign(new Error(`MCP error ${error.code}: ${error.message}`), {code: error.code, data: error.data}))
    else waiting?.done(result)
  }
  request(method, params, {timeout = 60000} = {}) {
    const id = this.next++
    return new Promise((resolve, reject) => {
      const settle = (act, value) => { clearTimeout(timer); this.pending.delete(id); act(value) }
      const timer = setTimeout(() => {
        this.notification({method: 'notifications/cancelled', params: {requestId: id, reason: 'timeout'}})
        settle(reject, new Error(`MCP error -32001: Request timed out after ${timeout} ms`))
      }, timeout)
      this.pending.set(id, {done: value => settle(resolve, value), fail: error => settle(reject, error)})
      this.transport.send({id, method, ...(params ? {params} : {})})
    })
  }
  notification(message) { this.transport.send(message) }
  setNotificationHandler(method, handler) { this.handlers.set(method, handler) }
  getServerVersion() { return this.server?.serverInfo }
  getServerCapabilities() { return this.server?.capabilities }
  getInstructions() { return this.server?.instructions }
  callTool(params, _schema, options) { return this.request('tools/call', params, options) }
  listTools(params, options) { return this.request('tools/list', params, options) }
  listResources(params, options) { return this.request('resources/list', params, options) }
  listResourceTemplates(params, options) { return this.request('resources/templates/list', params, options) }
  readResource(params, options) { return this.request('resources/read', params, options) }
  subscribeResource(params, options) { return this.request('resources/subscribe', params, options) }
  unsubscribeResource(params, options) { return this.request('resources/unsubscribe', params, options) }
  listPrompts(params, options) { return this.request('prompts/list', params, options) }
  getPrompt(params, options) { return this.request('prompts/get', params, options) }
  close() { return this.transport.close() }
}

export const ResourceUpdatedNotificationSchema = 'notifications/resources/updated'
