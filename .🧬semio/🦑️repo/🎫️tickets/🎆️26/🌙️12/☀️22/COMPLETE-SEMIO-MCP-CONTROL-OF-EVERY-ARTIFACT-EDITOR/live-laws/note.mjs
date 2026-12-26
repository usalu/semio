// 🧷️ What the two live laws share: throwaway folders below the system's temporary directory, one note document in each, and calls whose refusal is an answer. Env SOAK_MODELS, SOAK_CATALOG; argument: the gateway binary.
import {mkdirSync, mkdtempSync, readFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join, resolve} from 'node:path'
import {openSemio} from '../mcp-client.mjs'

export const gateway = resolve(process.argv[2])
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(process.env.SOAK_MODELS, 'utf8')
export const id = 'law-note'
export const problems = []

/** 📁️ A new folder only this run knows. */
export const throwaway = () => {
  const folder = mkdtempSync(join(tmpdir(), 'semio-live-law-'))
  mkdirSync(join(folder, 'space'))
  return folder
}

export const open = async (folder, name, client) => {
  const semio = await openSemio(join(folder, 'space'), join(folder, `${name}.log`), {gateway, catalog: process.env.SOAK_CATALOG, startupMs: 300000, client})
  semio.call = async (tool, args) => {
    const answer = await semio.client.callTool({name: tool, arguments: args}, undefined, {timeout: 600000}).catch(error => ({isError: true, structuredContent: {code: 'CLIENT', message: error.message}}))
    return {failed: answer.isError === true, ...answer.structuredContent}
  }
  semio.blocks = async () => (await semio.call('artifact_state', {artifactRef: id, facets: ['document']})).untrusted?.content?.facets?.document?.value?.json?.blocks?.map(block => block.id ?? block.text?.id ?? Object.values(block)[0]?.id) ?? []
  semio.history = async () => {
    const answer = await semio.call('history_get', {artifactRef: id, limit: 100})
    return {revision: answer.revision, rows: (answer.untrusted?.content?.entries ?? []).map(({editId, applied}) => ({editId, applied}))}
  }
  semio.prepare = (action, input) => semio.call('action_prepare', {capabilityId: `note.s.note.note@1/*#editor.cmd.${action}`, target: {artifactRef: id}, input})
  semio.invoke = prepared => prepared.failed ? Promise.resolve(prepared) : semio.call('action_invoke', {preparedActionHandle: prepared.preparedHandle, ...(prepared.expectedRevision ? {expectedRevision: prepared.expectedRevision} : {})})
  return semio
}

export const verdict = () => {
  console.log(problems.length ? `FAILED:\n${problems.join('\n')}` : 'ok: every case holds')
  process.exit(problems.length ? 1 : 0)
}
