// 🚪️ The turns in the gaps of the model wave, at most one per gap and alternating: a file gateway-request/<name> holds the path of a source clone, whose gateway is built into .cache/native-mcp/gateway-<name> (at most one after every third package); a file check-request/<name> holds one cargo check or test as JSON. Requests run in the order of the number in their name; a failure is noted and the wave goes on. test-wave.mjs runs it with made-up builds.
import {existsSync, mkdirSync, readFileSync, readdirSync, renameSync, statSync} from 'node:fs'
import {join} from 'node:path'

export const packagesBetween = 3
export const checkLimits = {minutes: 10, gibibytes: 5}

const number = name => Number(/\d+/u.exec(name)?.[0] ?? Number.MAX_SAFE_INTEGER)
const first = folder => existsSync(folder) ? readdirSync(folder).filter(entry => /^[\w.-]+$/u.test(entry) && statSync(join(folder, entry)).isFile()).sort((a, b) => number(a) - number(b) || a.localeCompare(b))[0] : undefined
const take = (folder, name) => {
  const text = readFileSync(join(folder, name), 'utf8')
  mkdirSync(join(folder, 'done'), {recursive: true})
  renameSync(join(folder, name), join(folder, 'done', name))
  return text
}
const source = path => { if (!path || !existsSync(join(path, '🧰️framework'))) throw Error(`no source clone at "${path}"`); return path }

/** 🧾️ One check request, refused unless every part is one the wave runs: {"source", "action": "check"|"test", "packages": […], "manifest"?, "filter"?, "minutes"?}. */
export function checkRequest(text) {
  const {source: tree, action, packages, manifest = 'aggregate-without-bim/Cargo.toml', filter = '', minutes = checkLimits.minutes} = JSON.parse(text)
  if (!['check', 'test'].includes(action)) throw Error(`action "${action}" is neither check nor test`)
  if (!Array.isArray(packages) || !packages.length || !packages.every(name => /^[A-Za-z0-9_][\w-]*$/u.test(name))) throw Error('packages must be a list of package names')
  if (!/^[\w:.]*$/u.test(filter)) throw Error('the filter holds more than a test name')
  if (manifest.split('/').includes('..') || !manifest.endsWith('Cargo.toml') || manifest.startsWith('/')) throw Error('the manifest must be a Cargo.toml inside the source')
  return {source: source(tree), action, packages, manifest, filter: action === 'test' ? filter : '', minutes: Math.min(Number(minutes) > 0 ? Number(minutes) : checkLimits.minutes, checkLimits.minutes)}
}

export const gapTurns = ({folder, note, freeGiB, room, build, check, checksMayStart = () => true}) => {
  let since = packagesBetween, last = 'check', told, held
  return async () => {
    const counted = since++
    try {
      const gatewayFolder = join(folder, 'gateway-request'), checkFolder = join(folder, 'check-request')
      const gateway = counted < packagesBetween - 1 ? undefined : first(gatewayFolder), asked = first(checkFolder), wanted = asked && checksMayStart() ? asked : undefined
      if (asked && !wanted && held !== asked) note(`check ${asked} waits for the lean/heavy boundary or for more free disk`)
      held = asked && !wanted ? asked : undefined
      const kind = gateway && (last === 'check' || !wanted) ? 'gateway' : wanted ? 'check' : undefined
      if (!kind) return
      const name = kind === 'gateway' ? gateway : wanted
      if (freeGiB() < room) { if (told !== name) note(`${kind} ${name} waits: ${freeGiB().toFixed(1)} GiB free, under ${room}`); told = name; return }
      last = kind
      if (kind === 'gateway') since = 0
      const text = take(kind === 'gateway' ? gatewayFolder : checkFolder, name)
      try {
        const request = kind === 'gateway' ? source(text.trim()) : checkRequest(text)
        note(`${kind} ${name}: running from ${kind === 'gateway' ? request : `${request.source}, ${request.action} ${request.packages.join(' ')}`}`)
        note(`${kind} ${name}: ${await (kind === 'gateway' ? build : check)(name, request)}`)
      } catch (error) { note(`${kind} ${name}: ERROR ${error.message}`) }
    } catch (error) { note(`gap turn: ERROR ${error.message}`) }
  }
}
