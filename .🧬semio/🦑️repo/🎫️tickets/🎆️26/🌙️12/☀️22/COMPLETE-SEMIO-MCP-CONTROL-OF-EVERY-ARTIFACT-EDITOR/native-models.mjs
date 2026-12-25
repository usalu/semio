// 🏗️ Component models and committed descriptors of every editor plugin, built from the frozen source copy (.cache/native-mcp/src, override MODEL_SOURCE). Run with Bun from anywhere: <bun> native-models.mjs <mode> [--group=<n>] [--again] [plugin …]
// --again builds named plugins again although their model is current: needed after their source changed in the copy, because the source stamp only follows a refresh of the whole copy
// Modes: dry-run (default: plan, paths, arguments and lockfiles, builds nothing) | prepare (the copy gets node_modules bound to itself and new files added to its own git index) | missing (what has no current model or descriptor) | units (one Cargo unit graph per plugin, compiles nothing: saved to 🗑️generated/H/closures.json) | estimate (build order and units each plugin adds to the kept shared set) | publish (the repository's `components describe` driver run inside the copy, group by group, small to large) | descriptors (compile with native-cargo.sh, then the repository's emitter binary and descriptor functions) | local (descriptors plus the component and actor image kept below .cache/native-mcp/local-models/<plugin> with a location manifest a directly started gateway reads; a local test build, no publication and no receipt)
// A write-protected MODEL_SOURCE (a frozen set) is only read: its committed descriptors stay as they are.
// descriptors and local need NATIVE_FIRST=1 (native-cargo.sh queue). MODEL_CARGO, MODEL_BUILD, MODEL_LOCAL and MODEL_OUT replace the Cargo wrapper, build folder, local model folder and status folder in tests (test-packing.sh)
// The repository product modules the script itself calls are read from the live tree (the copy holds TypeScript and schemas of different times); every source, manifest, lockfile, WIT, catalog and Rust file comes from the copy
// Stores, leases and capacity stay those of the live checkout (SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT). Descriptors and generated catalog files are written in the copy and mirrored to the live tree unless the live file changed meanwhile
// Every heavy child runs under `repo capacity run` (MODEL_MEMORY megabytes, MODEL_JOBS cores); exit 75 is resubmitted with its first queue time, a child the guard ended is not repeated. Live status: 🗑️generated/H/models.json
import {spawn, spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {appendFileSync, createWriteStream, existsSync, lstatSync, mkdirSync, readlinkSync, symlinkSync, unlinkSync, readFileSync, readdirSync, renameSync, rmSync, statSync, realpathSync, statfsSync, writeFileSync} from 'node:fs'
import {homedir} from 'node:os'
import {dirname, join, resolve} from 'node:path'
import {sourceStampV1} from './source-stamp.mjs'
import {linkLimits, planLink} from './link-plan.mjs'
import {removable} from './wave-units.mjs'

const ticket = import.meta.dirname
const root = resolve(ticket, '../../../../../../..')
const out = resolve(process.env.MODEL_OUT ?? join(ticket, '🗑️generated', 'H'))
const state = join(out, 'models.json')
const own = resolve(process.env.MODEL_BUILD ?? join(root, '.cache/native-mcp/models'))
const local = resolve(process.env.MODEL_LOCAL ?? join(root, '.cache/native-mcp/local-models'))
const nativeCargo = resolve(process.env.MODEL_CARGO ?? join(ticket, 'native-cargo.sh'))
const locationName = 'location.local-test.json'
const source = resolve(process.env.MODEL_SOURCE ?? join(root, '.cache/native-mcp/src'))
const stampCache = join(root, '.cache/native-mcp/source-stamp-cache.json')
const cargoHome = join(root, '.cache/native-mcp/home')
const catalog = '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'
process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT = root
const minimumFreeGiB = Number(process.env.MODEL_FLOOR_GIB ?? 8)
// with MODEL_ROOM_GIB a short disk makes the run wait instead of fail (the wave sets 14)
const roomGiB = Number(process.env.MODEL_ROOM_GIB ?? 0)
const describeFreeGiB = Number(process.env.MODEL_DESCRIBE_GIB ?? (roomGiB || 14))
const room = async (needed, what) => {
  for (let told = false; roomGiB && freeGiB() < needed; told = true) {
    if (!told) console.log(`${what}: waiting, ${freeGiB().toFixed(1)} of ${needed} GiB free`)
    await new Promise(done => setTimeout(done, 30000))
  }
}
const memory = Number(process.env.MODEL_MEMORY ?? 1536)
const jobs = Number(process.env.MODEL_JOBS ?? 2)
const mode = 'prototype'
// The live tree moves while other machines publish: a module folder in which a relative import has not arrived yet is loaded from the frozen copy as a whole
const transpiler = new Bun.Transpiler({loader: 'ts'})
const text = file => readFileSync(file, 'utf8').replace(/^#!.*/u, '')
const moduleOf = file => /^(.*?\/🔨️modules\/[^/]+)\//u.exec(file.slice(root.length))?.[1]
const stale = new Set()
const incoherent = entries => {
  const broken = new Set(), seen = new Set(), queue = entries.map(path => join(root, path))
  while (queue.length) {
    const file = queue.pop()
    if (seen.has(file) || !/\.(ts|tsx)$/u.test(file) || !existsSync(file)) continue
    seen.add(file)
    for (const {path} of transpiler.scanImports(text(file))) {
      if (!path.startsWith('.')) continue
      const found = ['', '.ts', '.js', '/index.ts'].map(end => resolve(dirname(file), path + end)).find(at => existsSync(at) && statSync(at).isFile())
      if (found) queue.push(found)
      else if (moduleOf(file)) broken.add(moduleOf(file))
    }
    // a half-published file can also name an export its dependency does not have yet: that file alone comes from the copy
    for (const [, names, path] of text(file).matchAll(/^\s*import\s*\{([^}]*)\}\s*from\s*["'](\.[^"']*)["']/gmu)) {
      const found = ['', '.ts', '.js', '/index.ts'].map(end => resolve(dirname(file), path + end)).find(at => existsSync(at) && statSync(at).isFile())
      const target = found && text(found)
      if (!target || /export\s*\*/u.test(target)) continue
      const missing = names.split(',').map(name => name.trim().split(/\s+as\s+/u)[0]).filter(name => name && !name.startsWith('type ') && !new RegExp(`\\b${name}\\b`, 'u').test(target))
      if (missing.length) if (missing.length && moduleOf(file)) stale.add(file)
    }
  }
  return broken
}
// The source is one coherent tree of one moment: the script's own repository modules come from there too, so that their interface version is the one of the components
const tools = resolve(process.env.MODEL_TOOLS ?? source)
const frozenModules = tools !== root ? new Set() : incoherent([...new Set([...readFileSync(import.meta.filename, 'utf8').matchAll(/load\(`\$\{(library|plugin|process_)\}([^`]+)`\)/gu)].map(([, name, path]) => ({library: '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library', plugin: '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin', process_: '🧰️framework/🔨️modules/🏃️process'})[name] + path))])
if (stale.size) console.log(`from the copy (a live export has not arrived): ${[...stale].map(file => file.slice(root.length + 1)).join(' ')}`)
if (frozenModules.size) console.log(`from the copy (a live import has not arrived): ${[...frozenModules].join(' ')}`)
if (frozenModules.size) Bun.plugin({name: 'coherent-modules', setup(builder) {
  builder.onLoad({filter: /\.tsx?$/u}, ({path}) => {
    const frozen = path.startsWith(root + '/') && !path.startsWith(source + '/') && (frozenModules.has(moduleOf(path)) || stale.has(path)) ? path.replace(root, source) : undefined
    return {contents: text(frozen && existsSync(frozen) ? frozen : path), loader: path.endsWith('.tsx') ? 'tsx' : 'ts'}
  })
}})
const load = path => import(join(tools, path))
const library = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
const plugin = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
const process_ = '🧰️framework/🔨️modules/🏃️process'
const compilerLane = process.platform === 'darwin' ? await load(`${library}/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts`) : undefined
const emitterManifest = join(source, plugin, '🖨️describe/📦️packages/🦀️rust/Cargo.toml')
const driverScript = `${library}/🎛️commands/🚀️release/📜️script.ts`

const [cargo, admission, profile, storage, driver, stage, closure, sources, contract, pairs] = await Promise.all([
  load(`${library}/⚡️caching/🦀️cargo/🟦️.ts`),
  load(`${library}/🏃️process/🦀️cargo/🎟️admission/🟦️.ts`),
  load(`${library}/🏗️build/🎚️mode/🦀️profile/🟦️.ts`),
  load(`${library}/📦️packages/🟦️typescript/💾️storage/🟦️.ts`),
  load(`${process_}/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`),
  load(`${plugin}/🖨️describe/🧩️component-stage/🟦️.ts`),
  load(`${plugin}/🏗️build/🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts`),
  load(`${plugin}/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts`),
  load(`${plugin}/📦️model/📋️contract/🟦️.ts`),
  load(`${plugin}/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts`),
])

const freeGiB = () => { const facts = statfsSync(root); return facts.bavail * facts.bsize / 2 ** 30 }
const relative = path => path.replace(source + '/', 'src:').replace(root + '/', '')
const json = path => existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : {}
const roster = json(join(ticket, 'editor-roster.json'))
const owners = [...new Set(roster.artifactKinds.map(kind => kind.owningPlugin))].sort()

function selection(wanted) {
  const unknown = wanted.filter(id => !owners.includes(id))
  if (unknown.length) throw Error(`Not an editor plugin: ${unknown.join(', ')}`)
  return cargo.componentPassPlanV1(source, new Set(wanted.length ? wanted : owners), mode).passes
    .map(pass => ({...pass, targets: pass.packages.map(row => stage.componentStageTargetV1(source, row.manifest))}))
}

const layoutOf = target => contract.componentModelLayoutV1(storage.repositoryCachePartitionRootV1(source, 'products'), {version: 1, mode, pluginId: target.pluginId, cratePath: target.cratePath})

function generationOf(target) {
  const layout = layoutOf(target)
  return existsSync(layout.head) ? contract.readComponentModelHeadV1(json(layout.head)).generation : undefined
}

function published(target) {
  const generation = generationOf(target)
  if (!generation) return {status: 'missing'}
  const directory = contract.componentModelGenerationPathV1(layoutOf(target), generation)
  const verdict = sources.readComponentSourceVerdictV1(directory, source)
  const bytes = existsSync(directory) ? readdirSync(directory).reduce((sum, name) => sum + statSync(join(directory, name)).size, 0) : 0
  return {status: verdict.kind, generation, bytes, directory: relative(directory), ...(verdict.kind === 'stale' ? {changed: verdict.changedCount} : {})}
}

function save(extra, plugins = {}) {
  mkdirSync(out, {recursive: true})
  const previous = json(state)
  const merged = {...previous.plugins}
  for (const [id, row] of Object.entries(plugins)) merged[id] = {...merged[id], ...row}
  writeFileSync(`${state}.next`, JSON.stringify({...previous, ...extra, updated: new Date().toISOString(), freeGiB: +freeGiB().toFixed(1), plugins: merged}, null, 1))
  renameSync(`${state}.next`, state)
}

function toolchain() {
  const channel = /channel\s*=\s*"([^"]+)"/u.exec(readFileSync(join(source, 'rust-toolchain.toml'), 'utf8'))[1]
  const toolchains = join(homedir(), '.rustup', 'toolchains')
  return join(toolchains, readdirSync(toolchains).find(name => name.startsWith(channel + '-')), 'bin')
}

function cargoEnvironment() {
  const directory = toolchain()
  return {...process.env, PATH: `${directory}:${process.env.PATH}`, RUSTC: join(directory, 'rustc'), RUSTC_WRAPPER: '', CARGO_BUILD_RUSTC_WRAPPER: '', CARGO_HOME: cargoHome, CARGO_TARGET_DIR: join(own, 't'), CARGO_BUILD_BUILD_DIR: join(own, 'b'), CARGO_INCREMENTAL: '0', SEMIO_BUILD_MODE: mode, SEMIO_LANGUAGE: 'en', SEMIO_PLUGIN_CATALOG: join(source, catalog), CARGO_UNSTABLE_FEATURE_UNIFICATION: 'true', CARGO_RESOLVER_FEATURE_UNIFICATION: driver.NATIVE_BUILD_DRIVER_POLICY_V1.featureUnification}
}

function watched(command, args, options, onLine) {
  return new Promise(done => {
    const child = spawn(command, args, {cwd: root, detached: process.platform !== 'win32', stdio: ['ignore', 'pipe', 'pipe'], ...options})
    let buffered = '', stopped = false
    const stop = () => { stopped = true; try { process.platform === 'win32' ? child.kill() : process.kill(-child.pid, 'SIGTERM') } catch {} }
    const guard = setInterval(() => { if (!stopped && freeGiB() < minimumFreeGiB) { console.error(`STOP: ${freeGiB().toFixed(1)} GiB free`); stop() } }, 2000)
    const signals = ['SIGINT', 'SIGTERM']
    for (const signal of signals) process.on(signal, stop)
    child.stdout.on('data', chunk => { if (!onLine) return process.stdout.write(chunk); const lines = (buffered + chunk).split('\n'); buffered = lines.pop(); lines.forEach(onLine) })
    child.stderr.on('data', chunk => { process.stderr.write(chunk); options.log?.write(chunk) })
    child.on('close', (status, signal) => { clearInterval(guard); for (const name of signals) process.off(name, stop); if (onLine && buffered) onLine(buffered); done(stopped ? 'stopped' : status ?? `signal ${signal}`) })
  })
}

const capacityArguments = (command, since, grant = memory) => ['capacity', 'run', `--memory=${grant}`, `--cpu=${jobs}`, `--queued-since=${since}`, '--', ...command]

/** 🤐️ Whether the shared store is silent: then `repo capacity run` hangs in a file check without a time limit (blocker g1-m14-668, see native-cargo.sh). */
const storeSilent = () => process.platform !== 'win32' && spawnSync('stat', [json(join(root, '.cache/f/machine.json')).storeRoot], {stdio: 'ignore', timeout: 5000, killSignal: 'SIGKILL'}).status !== 0

async function governed(command, options, onLine, grant) {
  const since = Date.now()
  if (storeSilent()) {
    for (let told = false; hostMiB().spareMiB < (grant ?? memory); told = true) {
      if (!told) console.error(`the shared store is silent: runs without repo capacity run once ${grant ?? memory} MB are spare`)
      await new Promise(done => setTimeout(done, 5000))
    }
    return watched(command[0], command.slice(1), {...options, shell: false}, onLine)
  }
  for (let refused = 0; ; ) {
    const status = await watched('repo', capacityArguments(command, since, grant), {...options, shell: process.platform === 'win32'}, onLine)
    if (status !== 75 && !(status === 2 && ++refused < 10)) return status
    console.error('no capacity yet, keeping the place in the line')
    await new Promise(done => setTimeout(done, 5000))
  }
}

const ended = status => status === 'stopped' || status === 137 || status === 143 || String(status).startsWith('signal')

function selectors(manifest, producer, target, compositions) {
  return admission.cargoProfileConfigurationV1(source, manifest, {version: 1, mode, target, producer, operation: 'build', ...(compositions ? {compositions} : {})})
}

function passArguments(pass, base) {
  const args = profile.appendCargoProfileSelectorsV1(base(pass), selectors(pass.manifest, 'artifact', pass.target, pass.packages.map(row => row.name)))
  // MODEL_LEAN links a thin-LTO component lean for a measurement, without a change of the source and its stamp
  const linked = process.env.MODEL_LEAN ? args.map(argument => argument.startsWith(`--config=profile.${mode}.lto=`) ? `--config=profile.${mode}.lto="off"` : argument) : args
  // MODEL_NAMES keeps the wasm name section, so that a guest profile reads as function names; the instructions are the same
  return process.env.MODEL_NAMES ? linked.map(argument => argument.startsWith(`--config=profile.${mode}.strip=`) ? `--config=profile.${mode}.strip="none"` : argument) : linked
}

function queue(wanted, size) {
  const known = json(state).plugins ?? {}
  const weight = target => known[target.pluginId]?.units ?? Number.MAX_SAFE_INTEGER
  const passes = selection(wanted).map(pass => ({...pass, targets: [...pass.targets].sort((a, b) => weight(a) - weight(b) || a.pluginId.localeCompare(b.pluginId))}))
  const smallest = passes.flatMap(pass => pass.targets).sort((a, b) => weight(a) - weight(b))[0]
  const groups = []
  for (const pass of passes) {
    const rest = pass.targets.filter(target => target !== smallest)
    if (pass.targets.includes(smallest)) groups.push({pass: pass.id, targets: [smallest], weight: -1})
    for (let index = 0; index < rest.length; index += size) {
      const targets = rest.slice(index, index + size)
      groups.push({pass: pass.id, targets, weight: Math.max(...targets.map(weight))})
    }
  }
  return groups.sort((a, b) => a.weight - b.weight)
}

const describeSegments = ids => ['describe', ...ids, '--profile', mode, '--facet', 'model']
const publishCommand = ids => ['repo', 'run', 'workspace:components', '--', ...describeSegments(ids)]

const inCopy = args => ['-Zunstable-options', '-C', source, ...args]

// taken once per run, before anything is built: a copy that changes during a run leaves models that the next run sees as stale
let stamped
const sourceStamp = () => stamped ??= sourceStampV1(source, stampCache)

const copyNeeds = ['.gitignore', '.nxignore', '.mcp.json', 'bun.lock', '📜️script.ts', '🟦️.ts', '🔒️dependencies.json', '.🧬semio/🦑️repo/📋️config.toml']

function routeBlockers() {
  const blockers = []
  const absent = copyNeeds.filter(path => existsSync(join(root, path)) && !existsSync(join(source, path)))
  if (absent.length) blockers.push(`the copy lacks ${absent.join(' ')} (freeze.py FILES must list them)`)
  if (!ownCheckout()) blockers.push(`the copy is no git checkout of its own, so the build graph sees no files in it (someone allowed to run git must: git -C ${source} init)`)
  if (compilerLane && !compilerLane.repositoryAdoptableDarwinCompilerPlacementV1(source)) blockers.push('this Mac has no case-sensitive compiler lane for the copy, so the graph service refuses to plan (see report-H.md, fifth round, before running any setup)')
  return blockers
}

const lstat = path => { try { return lstatSync(path) } catch { return undefined } }

function link(target, path, type) {
  const present = lstat(path)
  if (present?.isSymbolicLink()) { if (readlinkSync(path) === target) return; unlinkSync(path) }
  else if (present) return
  symlinkSync(target, path, type)
}

function overlayModules(installed, own) {
  if (lstat(own)?.isSymbolicLink()) unlinkSync(own)
  mkdirSync(own, {recursive: true})
  const real = realpathSync(installed)
  for (const entry of readdirSync(real, {withFileTypes: true})) {
    const from = join(real, entry.name), to = join(own, entry.name)
    if (entry.isDirectory() && entry.name.startsWith('@')) { overlayModules(from, to); continue }
    const aim = entry.isSymbolicLink() ? resolve(real, readlinkSync(from)) : from
    const workspace = aim.startsWith(root + '/') && !aim.startsWith(join(root, '.cache') + '/') && !aim.includes('/node_modules')
    link(workspace ? join(source, aim.slice(root.length + 1)) : from, to, process.platform === 'win32' ? 'junction' : undefined)
  }
}

function bindModules() {
  const visit = directory => {
    const installed = join(root, directory.slice(source.length + 1), 'node_modules')
    if (existsSync(installed)) overlayModules(installed, join(directory, 'node_modules'))
    for (const entry of readdirSync(directory, {withFileTypes: true})) if (entry.isDirectory() && !['node_modules', '.git', '.cache', 'target', 'dist'].includes(entry.name)) visit(join(directory, entry.name))
  }
  visit(source)
}

const git = args => spawnSync('git', ['-C', source, ...args], {encoding: 'utf8', maxBuffer: 1 << 26, env: Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith('GIT_')))})

function ownCheckout() {
  const top = git(['rev-parse', '--show-toplevel']).stdout.trim()
  return Boolean(top) && realpathSync(top) === realpathSync(source)
}

function prepareCopy() {
  if (!ownCheckout()) throw Error(`The copy is no git checkout of its own: ${source}`)
  bindModules()
  const added = git(['add', '-N', '.'])
  if (added.status !== 0) throw Error(`git add -N in the copy: ${added.stderr.trim().split('\n')[0]}`)
}

function files(directory) {
  if (!existsSync(directory)) return []
  return readdirSync(directory, {withFileTypes: true}).flatMap(entry => entry.isDirectory() ? files(join(directory, entry.name)) : entry.isFile() ? [join(directory, entry.name)] : [])
}

const bytesOf = path => existsSync(path) ? readFileSync(path) : undefined
const same = (a, b) => a === undefined ? b === undefined : b !== undefined && a.equals(b)

function outputsOf(targets) {
  const descriptorFiles = targets.flatMap(target => ['🔣️.json', '🛂️.descriptor.semio'].map(name => join(target.ownerRoot, name)))
  return [...descriptorFiles, ...files(join(source, catalog))].map(path => path.slice(source.length + 1))
}

const remember = targets => new Map(outputsOf(targets).map(path => [path, bytesOf(join(source, path))]))

function mirror(targets, before) {
  const written = [], conflicts = []
  for (const path of new Set([...before.keys(), ...outputsOf(targets)])) {
    const after = bytesOf(join(source, path)), live = bytesOf(join(root, path))
    if (after === undefined || same(before.get(path), after) || same(live, after)) continue
    if (!same(live, before.get(path))) { conflicts.push(path); continue }
    mkdirSync(dirname(join(root, path)), {recursive: true})
    writeFileSync(join(root, path), after)
    written.push(path)
  }
  if (written.length) console.log(`mirrored to the live tree: ${written.join(' ')}`)
  if (conflicts.length) console.error(`NOT mirrored, changed in the live tree meanwhile: ${conflicts.join(' ')}`)
  if (written.length || conflicts.length) save({mirror: {written: [...(json(state).mirror?.written ?? []), ...written], conflicts: [...(json(state).mirror?.conflicts ?? []), ...conflicts]}})
}

const workspaces = ['Cargo.toml', '✏️s/Cargo.toml', '🧰️framework/Cargo.toml', '🌎️hub/Cargo.toml', '✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.toml'].map(path => join(source, path))

function metadata(manifest, flags) {
  const result = spawnSync(join(toolchain(), 'cargo'), inCopy(['metadata', ...flags, '--offline', '--format-version', '1', '--manifest-path', manifest]), {cwd: root, env: cargoEnvironment(), stdio: ['ignore', 'ignore', 'pipe'], encoding: 'utf8'})
  return result.status === 0 ? undefined : result.stderr.trim().split('\n').slice(0, 3).join(' ')
}

const lockState = manifest => !metadata(manifest, ['--locked']) ? 'matches' : metadata(manifest, []) ?? 'matches after an offline update of the copy'

const usedBy = passes => [...new Set([join(source, 'Cargo.toml'), ...passes.map(pass => pass.manifest)])]

function relock(wanted) {
  const broken = usedBy(selection(wanted)).map(manifest => [manifest, lockState(manifest)]).filter(([, locked]) => !locked.startsWith('matches'))
  if (broken.length) throw Error(broken.map(([manifest, locked]) => `${relative(manifest)}: ${locked}`).join('; '))
}

function dryRun(wanted, size) {
  const passes = selection(wanted)
  const problems = []
  const check = (ok, what) => { if (!ok) problems.push(what) }
  const used = usedBy(passes)
  for (const manifest of new Set([...workspaces, ...used])) {
    const locked = lockState(manifest)
    console.log(`lockfile ${relative(manifest)}${used.includes(manifest) ? '' : ' (not used by these plugins)'}: ${locked}`)
    check(!used.includes(manifest) || locked.startsWith('matches'), `lockfile of ${relative(manifest)}`)
  }
  for (const path of [driverScript, `${library}/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts`, `${catalog}/🔌️plugins.json`]) check(existsSync(join(source, path)), `missing ${path} in the copy`)
  check(existsSync(join(cargoHome, 'registry/cache')), 'Cargo home of native-cargo.sh')
  const products = storage.repositoryCachePartitionRootV1(source, 'products')
  console.log(`models are published below ${products}`)
  check(products.startsWith(join(root, '.cache/b/p')), 'products store is not the live one')
  check(spawnSync('repo', ['capacity', 'status', '--json'], {cwd: root, env: {...process.env, SEMIO_LANGUAGE: 'en'}, stdio: 'ignore', shell: process.platform === 'win32'}).status === 0, 'repo capacity status')
  for (const pass of passes) {
    check(passArguments(pass, driver.nativeBuildPassArgsV1).includes('--locked'), `arguments of pass ${pass.id}`)
    for (const target of pass.targets) {
      check(existsSync(target.manifestPath) && target.manifestPath.startsWith(source), `manifest of ${target.pluginId}`)
      check(existsSync(target.ownerRoot), `owner of ${target.pluginId}`)
      layoutOf(target)
    }
  }
  const rows = json(join(source, catalog, '🔌️plugins.json')).plugins ?? json(join(source, catalog, '🔌️plugins.json'))
  for (const target of passes.flatMap(pass => pass.targets)) {
    check(rows.some(row => row.pluginId === target.pluginId && row.cratePath === target.cratePath), `catalog row of ${target.pluginId}`)
    check(Boolean(localLayout(target).directory), `local layout of ${target.pluginId}`)
  }
  check(existsSync(nativeCargo), 'native-cargo.sh')
  const groups = queue(wanted, size)
  const status = Object.fromEntries(groups.flatMap(group => group.targets).map(target => [target.pluginId, published(target)]))
  for (const [index, group] of groups.entries()) {
    const ids = group.targets.map(target => target.pluginId)
    const accepted = closure.componentsDescribePlanV1({repoRoot: source, mode, sameCheckout: true, platform: process.platform, segments: describeSegments(ids).slice(1)})
    check(accepted.plan.passes.length === 1, `group ${index + 1} spans ${accepted.plan.passes.length} passes`)
    console.log(`${String(index + 1).padStart(2)} ${group.pass}: ${ids.map(id => status[id].status === 'current' ? `${id} (current)` : id).join(' ')}`)
  }
  for (const id of groups.flatMap(group => group.targets).map(target => target.pluginId)) {
    const manifests = usedBy(selection([id])).map(relative)
    const mine = problems.filter(problem => problem.endsWith(` ${id}`) || manifests.some(manifest => problem === `lockfile of ${manifest}`))
    console.log(mine.length ? `NOT READY ${id}: ${mine.join('; ')}` : `ready ${id}`)
  }
  const stale = Object.values(status).filter(row => row.status !== 'current').length
  console.log(`${groups.length} groups, ${stale} models to build, free ${freeGiB().toFixed(1)} GiB, floor ${minimumFreeGiB} GiB, source ${relative(source)} ${sourceStamp()}`)
  const blockers = routeBlockers()
  console.log(`descriptors and local route: ${problems.length ? `NOT READY: ${problems.join('; ')}` : 'READY'}`)
  console.log(`publish route: ${problems.length || blockers.length ? `NOT READY: ${[...problems, ...blockers].join('; ')}` : 'READY'}`)
  save({dryRun: {problems, publishBlockers: blockers, groups: groups.map(group => group.targets.map(target => target.pluginId))}}, Object.fromEntries(Object.entries(status).map(([id, model]) => [id, {model}])))
  process.exitCode = problems.length || blockers.length ? 1 : 0
}

function missing(wanted, size) {
  const known = json(state).plugins ?? {}
  const rows = queue(wanted, size).flatMap(group => group.targets).map(target => ({id: target.pluginId, model: published(target).status, local: localModel(target), descriptor: known[target.pluginId]?.source === sourceStamp() ? known[target.pluginId].descriptor : 'not built', last: known[target.pluginId]?.state}))
  const open = rows.filter(row => row.local !== 'current' || !['unchanged', 'rewritten'].includes(row.descriptor))
  for (const row of open) console.log(`${row.id}: local model ${row.local}, published ${row.model}, descriptor ${row.descriptor}${row.last ? `, last run ${row.last}` : ''}`)
  console.log(`${rows.filter(row => row.local !== 'current').length} of ${rows.length} local models missing or stale, ${rows.filter(row => !['unchanged', 'rewritten'].includes(row.descriptor)).length} descriptors not built from this source`)
  process.exitCode = open.length ? 1 : 0
}

const closuresFile = join(out, 'closures.json')
const packageOf = unit => { const [, fragment] = unit.pkg_id.split('#'); const path = unit.pkg_id.split('#')[0]; return fragment.includes('@') ? fragment.split('@')[0] : /^\d/u.test(fragment) ? path.split('?')[0].split('/').at(-1) : fragment }

async function units(wanted) {
  relock(wanted)
  const stamp = sourceStamp()
  const known = json(closuresFile)
  const plugins = known.source === stamp ? known.plugins : {}
  for (const pass of selection(wanted)) for (const target of pass.targets) {
    if (plugins[target.pluginId]) continue
    const solo = {...pass, targets: [target], packages: pass.packages.filter(row => row.name === target.packageName)}
    let graph
    const status = await governed([join(toolchain(), 'cargo'), ...inCopy(passArguments(solo, driver.nativeBuildUnitGraphArgsV1))], {env: {...cargoEnvironment(), CARGO_NET_OFFLINE: 'true'}}, line => { if (line.startsWith('{"version"')) graph = JSON.parse(line) }, 1024)
    if (status !== 0 || !graph) { console.error(`${target.pluginId}: cargo ended ${status}`); process.exitCode = 1; continue }
    const keys = [...new Set(graph.units.map(unit => `${packageOf(unit)} ${createHash('sha256').update(driver.unitGraphIdentityV1(unit) + JSON.stringify(unit.profile)).digest('hex').slice(0, 16)}`))]
    plugins[target.pluginId] = {pass: pass.id, keys}
    mkdirSync(out, {recursive: true})
    writeFileSync(`${closuresFile}.next`, JSON.stringify({source: stamp, plugins}))
    renameSync(`${closuresFile}.next`, closuresFile)
    console.log(`${target.pluginId}: ${keys.length} units`)
  }
}

const nameOfKey = key => key.slice(0, key.indexOf(' '))

/** 🧮️ Packages that only one plugin's graph names: their outputs serve no later build. */
function ownedPackages(plugins) {
  const users = new Map()
  for (const [id, row] of Object.entries(plugins)) for (const key of row.keys) users.set(nameOfKey(key), (users.get(nameOfKey(key)) ?? new Set()).add(id))
  return new Set([...users].filter(([, ids]) => ids.size === 1).map(([name]) => name))
}

/** 🚶️ Nearest neighbour first: the next plugin is the one that adds the fewest units to the kept shared set. */
function buildOrder(plugins, ids) {
  const owned = ownedPackages(plugins)
  const built = new Set(), rows = [], open = new Set(ids.filter(id => plugins[id]))
  const fresh = id => plugins[id].keys.filter(key => !built.has(key)).length
  while (open.size) {
    const id = rows.length ? [...open].sort((a, b) => fresh(a) - fresh(b) || a.localeCompare(b))[0] : [...open].sort((a, b) => plugins[b].keys.length - plugins[a].keys.length)[0]
    rows.push({id, units: plugins[id].keys.length, added: fresh(id), owned: plugins[id].keys.filter(key => owned.has(nameOfKey(key))).length})
    for (const key of plugins[id].keys) if (!owned.has(nameOfKey(key))) built.add(key)
    open.delete(id)
  }
  return rows
}

function estimate(wanted) {
  const {plugins = {}} = json(closuresFile)
  const rows = buildOrder(plugins, wanted.length ? wanted : owners)
  for (const [index, row] of rows.entries()) console.log(`${String(index + 1).padStart(2)} ${row.id}: ${row.units} units, ${row.added} to compile, ${row.owned} only its own`)
  console.log(`${rows.length} of ${owners.length} plugins measured, ${rows.reduce((sum, row) => sum + row.added, 0)} units to compile in all, ${new Set(Object.values(plugins).flatMap(row => row.keys)).size} distinct`)
}

async function publish(wanted, size) {
  const blockers = routeBlockers()
  if (blockers.length) throw Error(`Publish route not ready: ${blockers.join('; ')}`)
  relock(wanted)
  prepareCopy()
  const groups = queue(wanted, size)
  const started = Date.now()
  save({publish: {running: true, groups: groups.length}}, Object.fromEntries(groups.flatMap((group, index) => group.targets.map(target => [target.pluginId, {state: 'queued', group: index + 1}]))))
  const log = createWriteStream(join(out, 'publish.log'), {flags: 'a'})
  const pending = [...groups]
  let outcome = 'done', barren = 0
  for (let index = 0; index < pending.length; index++) {
    const group = pending[index]
    const stale = group.targets.filter(target => published(target).status !== 'current')
    for (const target of group.targets.filter(row => !stale.includes(row))) save({}, {[target.pluginId]: {state: 'current', model: published(target)}})
    if (!stale.length) continue
    if (freeGiB() < minimumFreeGiB + stale.length * 0.3) { outcome = `disk: ${freeGiB().toFixed(1)} GiB free before group ${index + 1}`; break }
    const before = new Map(stale.map(target => [target.pluginId, generationOf(target)]))
    const outputs = remember(stale)
    const since = Date.now(), freeBefore = +freeGiB().toFixed(1)
    const fresh = new Set()
    const look = () => {
      for (const target of stale) {
        if (fresh.has(target.pluginId) || generationOf(target) === before.get(target.pluginId)) continue
        fresh.add(target.pluginId)
        save({}, {[target.pluginId]: {state: 'published', seconds: Math.round((Date.now() - since) / 1000), model: published(target)}})
        console.log(`PUBLISHED ${target.pluginId}`)
      }
    }
    save({publish: {running: true, groups: pending.length, group: index + 1, pass: group.pass, since: new Date(since).toISOString()}}, Object.fromEntries(stale.map(target => [target.pluginId, {state: 'building'}])))
    const watcher = setInterval(() => { look(); save({seconds: Math.round((Date.now() - started) / 1000)}) }, 10000)
    prepareCopy()
    const status = await governed(publishCommand(stale.map(target => target.pluginId)), {cwd: source, env: {...process.env, SEMIO_BUILD_MODE: mode, SEMIO_LANGUAGE: 'en'}, log})
    clearInterval(watcher)
    look()
    mirror(stale, outputs)
    const failed = stale.filter(target => !fresh.has(target.pluginId) && published(target).status !== 'current')
    save({lastGroup: {group: index + 1, exit: status, seconds: Math.round((Date.now() - since) / 1000), freeBefore, freeAfter: +freeGiB().toFixed(1)}}, Object.fromEntries(failed.map(target => [target.pluginId, {state: ended(status) ? 'ended by guard' : 'failed', exit: status}])))
    if (status === 'stopped' || String(status).startsWith('signal')) { outcome = `group ${index + 1} was stopped (${status})`; break }
    barren = failed.length === stale.length ? barren + 1 : 0
    if (barren === 3) { outcome = `three groups in a row published nothing (last exit ${status}); see publish.log`; break }
    if (!ended(status) && stale.length > 1) pending.push(...failed.map(target => ({pass: group.pass, targets: [target]})))
  }
  log.end()
  const left = groups.flatMap(group => group.targets).filter(target => published(target).status !== 'current').map(target => target.pluginId)
  save({publish: {running: false, outcome, left, seconds: Math.round((Date.now() - started) / 1000)}})
  console.log(`${outcome}; ${left.length} models left`)
  process.exitCode = left.length ? 1 : 0
}

const localLayout = target => contract.componentModelLayoutV1(join(local, target.pluginId), {version: 1, mode, pluginId: target.pluginId, cratePath: target.cratePath})
const localLabel = id => json(join(local, id, 'local-test-build.json'))

function localModel(target) {
  const label = localLabel(target.pluginId)
  if (!label.location) return 'missing'
  if (!['📦️component.wasm', '🔣️.json', '🛂️.descriptor.semio'].every(name => existsSync(join(label.location.root, name)))) return 'missing'
  return label.source === sourceStamp() ? 'current' : 'stale'
}

function writeManifest(path, models) {
  const text = JSON.stringify({version: 1, mode, models})
  if (Buffer.byteLength(text) > 24000 || models.length > 128) throw Error(`The gateway refuses a manifest of ${Buffer.byteLength(text)} bytes and ${models.length} models`)
  writeFileSync(`${path}.next`, text)
  renameSync(`${path}.next`, path)
}

function keepModel(target, image, scratch, semanticSha256, stamp) {
  const component = readFileSync(image)
  const sha = createHash('sha256').update(component).digest('hex')
  const directory = join(localLayout(target).directory, sha.slice(0, 24))
  rmSync(join(local, target.pluginId), {recursive: true, force: true})
  mkdirSync(directory, {recursive: true})
  writeFileSync(join(directory, '📦️component.wasm'), component)
  for (const name of ['🔣️.json', '🛂️.descriptor.semio']) writeFileSync(join(directory, name), readFileSync(join(scratch, name)))
  const actor = bytesOf(join(scratch, '📦️actor.semio'))
  if (actor) writeFileSync(join(directory, '📦️actor.semio'), actor)
  // macOS keeps the image and the component transparently compressed (about a fifth on disk); readers see the same bytes
  if (process.platform === 'darwin') for (const file of ['📦️component.wasm', '📦️actor.semio'].map(name => join(directory, name)).filter(existsSync)) {
    if (spawnSync('ditto', ['--noclone', '--hfsCompression', file, `${file}.compressed`]).status === 0) renameSync(`${file}.compressed`, file)
    else rmSync(`${file}.compressed`, {force: true})
  }
  const location = {pluginId: target.pluginId, cratePath: target.cratePath, root: directory, ...(actor ? {preparedActor: {imageSha256: createHash('sha256').update(actor).digest('hex'), imageBytes: actor.length}} : {})}
  writeManifest(join(local, target.pluginId, locationName), [location])
  writeFileSync(join(local, target.pluginId, 'local-test-build.json'), JSON.stringify({label: 'local test build: plain Cargo, not published evidence, no receipt', source: stamp, componentSha256: sha, semanticSha256, built: new Date().toISOString(), location}, null, 1))
  writeManifest(join(local, locationName), readdirSync(local).map(localLabel).filter(label => label.source === stamp).map(label => label.location))
}

// native-cargo.sh runs Cargo inside the tree it builds: relative manifest paths must resolve in this source, not in the build copy
const nativeBuild = (args, onLine, extra = {}) => watched('bash', [nativeCargo, ...args, '--target-dir', join(own, 't'), '--config', `build.build-dir=${JSON.stringify(join(own, 'b'))}`], {env: {...cargoEnvironment(), NATIVE_SOURCE: source, ...extra}}, onLine)

const linkReservations = json(join(ticket, 'link-memory.json'))
const linkMiB = pass => process.env.MODEL_LEAN || pass.id.includes('lean') ? linkReservations.lean : linkReservations.measured[pass.targets[0].pluginId] ?? linkReservations.other
const hostMiB = () => {
  const text = spawnSync('repo', ['capacity', 'status'], {cwd: root, encoding: 'utf8', env: {...process.env, SEMIO_LANGUAGE: 'en'}}).stdout ?? ''
  return {spareMiB: Number(/floor \d+ MB, (-?\d+) MB spare/u.exec(text)?.[1] ?? linkLimits.most), availableMiB: Number(/(\d+) MB available of/u.exec(text)?.[1] ?? linkLimits.startAvailable)}
}
const heavyLock = join(root, '.cache/native-mcp/heavy-link.lock')
const tell = text => {
  console.log(text)
  if (process.env.MODEL_STATUS) appendFileSync(process.env.MODEL_STATUS, `${new Date().toTimeString().slice(0, 8)} ${text}\n`)
}

/** 🔗️ The second Cargo run of a package (link-plan.mjs): a heavy link holds heavy-link.lock, so that none of our builds or gateways runs beside it, and starts when enough memory is available or after ten minutes anyway. */
async function linkStep(args, read, pass) {
  const plugin = pass.targets[0].pluginId, peakMiB = linkMiB(pass), since = Date.now()
  const measured = join(out, `link-${plugin}.time`)
  rmSync(measured, {force: true})
  try {
    let plan
    for (let told = false; ; told = true) {
      const host = hostMiB()
      plan = planLink({peakMiB, ...host, waitedMinutes: (Date.now() - since) / 60000})
      if (plan.alone && !existsSync(heavyLock)) writeFileSync(heavyLock, `${process.pid} ${process.env.NATIVE_SLOT ?? ''}\n`)
      if (plan.action === 'link') break
      if (!told) tell(`${plugin}: the link peaks near ${peakMiB} MB and ${host.availableMiB} MB are available; it runs alone and starts at ${linkLimits.startAvailable} MB or after ${linkLimits.waitMinutes} minutes`)
      await new Promise(done => setTimeout(done, 30000))
    }
    if (plan.alone) tell(`${plugin}: heavy link with ${plan.threads} threads, ${plan.reserveMiB} MB reserved: it peaks ABOVE its reservation on this machine (near ${peakMiB} MB)${plan.anyway ? '; started without the free memory it wants' : ''}`)
    const crate = pass.targets[0].packageName.replaceAll('-', '_')
    const status = await nativeBuild(args, read, {NATIVE_LINK_JOBS: String(plan.threads), NATIVE_RESERVE: String(plan.reserveMiB), NATIVE_MEMORY: String(plan.reserveMiB), NATIVE_WRAPPER: join(ticket, 'time-link.sh'), NATIVE_TIME_CRATE: crate, NATIVE_TIME_FILE: measured})
    const facts = existsSync(measured) ? readFileSync(measured, 'utf8') : ''
    const peak = Number(/(\d+)\s+peak memory footprint/u.exec(facts)?.[1] ?? /(\d+)\s+maximum resident set size/u.exec(facts)?.[1] ?? 0) / 2 ** 20
    if (peak) tell(`${plugin}: link measured, peak ${Math.round(peak)} MB, ${/([\d.]+) real/u.exec(facts)?.[1]} s with ${plan.threads} threads`)
    return status
  } finally {
    if (existsSync(heavyLock) && readFileSync(heavyLock, 'utf8').startsWith(`${process.pid} `)) rmSync(heavyLock)
  }
}

/** 🧮️ The link reservation of each named plugin, one line each. */
function reserve(wanted) {
  for (const pass of selection(wanted)) for (const target of pass.targets) console.log(`reserve ${target.pluginId} ${linkMiB({...pass, targets: [target]})}`)
}

async function describeAll(wanted, keep) {
  if (!process.env.NATIVE_FIRST) throw Error('Set NATIVE_FIRST=1: native-cargo.sh only builds for the one who runs the builds')
  relock(wanted)
  const host = /host: (\S+)/u.exec(spawnSync(join(toolchain(), 'rustc'), ['-vV'], {encoding: 'utf8'}).stdout)[1]
  const stamp = sourceStamp()
  const done = target => { if (again) return false; const row = json(state).plugins?.[target.pluginId]; return keep ? localModel(target) === 'current' : row?.source === stamp && ['unchanged', 'rewritten'].includes(row.descriptor) }
  if (!wanted.length) await units(owners)
  const {plugins: closures = {}, source: measured} = json(closuresFile)
  const open = selection(wanted).flatMap(pass => pass.targets.filter(target => !done(target)).map(target => ({...pass, targets: [target], packages: pass.packages.filter(row => row.name === target.packageName)})))
  const complete = owners.every(id => closures[id])
  if (measured && measured !== stamp) console.log(`the unit graphs were measured on source ${measured}, building ${stamp}`)
  const sorted = buildOrder(closures, open.map(pass => pass.targets[0].pluginId)).map(row => row.id)
  const order = [...sorted, ...open.map(pass => pass.targets[0].pluginId).filter(id => !sorted.includes(id))]
  const passes = order.map(id => open.find(pass => pass.targets[0].pluginId === id))
  const owned = complete ? ownedPackages(closures) : new Set()
  if (!passes.length) return console.log(`every ${keep ? 'local model' : 'descriptor'} is already built from this source`)
  const emitter = join(own, 't', mode, `semio-plugin-describe${process.platform === 'win32' ? '.exe' : ''}`)
  if (!existsSync(emitter) || json(state).emitter !== stamp) {
    const build = ['build', '--locked', '--manifest-path', emitterManifest, '-p', 'semio-plugin-describe', '--bin', 'semio-plugin-describe', '--profile', mode]
    const status = await nativeBuild(profile.appendCargoProfileSelectorsV1(build, selectors(emitterManifest, 'descriptor-emitter', host)))
    if (status !== 0) throw Error(`Descriptor emitter build ended ${status}`)
    save({emitter: stamp})
  }
  for (const [index, pass] of passes.entries()) {
    await room(minimumFreeGiB, `group ${index + 1}`)
    if (freeGiB() < minimumFreeGiB) { console.error(`STOP: ${freeGiB().toFixed(1)} GiB free`); process.exitCode = 1; return }
    console.log(`group ${index + 1}/${passes.length} ${pass.id}: ${pass.targets.map(target => target.pluginId).join(' ')}`)
    const images = new Map()
    const read = line => {
      let message
      try { message = JSON.parse(line) } catch { return }
      if (message.reason === 'compiler-message' && message.message.level === 'error') return console.error(message.message.rendered)
      const image = message.reason === 'compiler-artifact' && message.filenames.find(name => name.endsWith('.wasm'))
      if (image) images.set(resolve(message.manifest_path), image)
    }
    const args = passArguments(pass, driver.nativeBuildPassArgsV1)
    const linked = pass.targets.map(target => [target, json(state).plugins?.[target.pluginId]])
    const resume = !again && linked.every(([, row]) => row?.source === stamp && row.image && existsSync(row.image))
    let status = 0
    if (resume) {
      for (const [target, row] of linked) images.set(resolve(target.manifestPath), row.image)
      console.log(`only the description is left of ${pass.targets[0].pluginId}: the component of this source is still linked`)
    } else {
      const before = Date.now()
      const shared = await nativeBuild(args, read, {NATIVE_WRAPPER: join(ticket, 'skip-final.sh'), NATIVE_SKIP_CRATE: pass.targets[0].packageName.replaceAll('-', '_')})
      if (shared === 'stopped' || String(shared).startsWith('signal')) { process.exitCode = 1; return }
      const between = Date.now()
      status = await linkStep(args, read, pass)
    console.log(`timing ${pass.targets[0].pluginId}: dependencies ${Math.round((between - before) / 1000)} s, final step ${Math.round((Date.now() - between) / 1000)} s`)
      for (const target of pass.targets) {
        const image = images.get(resolve(target.manifestPath))
        if (image) save({}, {[target.pluginId]: {descriptor: 'linked, not described', image, source: stamp}})
      }
    }
    const outputs = remember(pass.targets)
    const packed = []
    const unitFolders = ['.', pass.target].map(platform => join(own, 'b', platform, mode, 'build')).filter(existsSync)
    for (const target of pass.targets) for (const built of unitFolders) for (const name of readdirSync(built)) {
      if ((name === target.packageName || (pass.targets.length === 1 && owned.has(name))) && !images.get(resolve(target.manifestPath))?.startsWith(join(built, name, ''))) rmSync(join(built, name), {recursive: true, force: true})
    }
    for (const target of pass.targets) {
      const image = images.get(resolve(target.manifestPath))
      if (!image) { save({}, {[target.pluginId]: {descriptor: ended(status) ? `build ended ${status}` : 'compile failed', source: stamp}}); process.exitCode = 1; continue }
      await room(describeFreeGiB, `${target.pluginId}: description`)
      if (freeGiB() < describeFreeGiB) {
        console.error(`${target.pluginId}: linked, but only ${freeGiB().toFixed(1)} of ${describeFreeGiB} GiB are free to describe it; run the same command again once there is room`)
        process.exitCode = 1
        continue
      }
      const scratch = join(out, 'describe', target.pluginId)
      rmSync(scratch, {recursive: true, force: true})
      mkdirSync(scratch, {recursive: true})
      try {
        const run = await governed([emitter, 'describe', image, '--out', scratch, ...(keep ? ['--prepare-actor'] : [])], {env: cargoEnvironment()})
        if (run !== 0) throw Error(`emitter ended ${run}`)
        const jsonBytes = readFileSync(join(scratch, '🔣️.json')), packBytes = readFileSync(join(scratch, '🛂️.descriptor.semio'))
        const pair = pairs.verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes)
        if (pair.pluginId !== target.pluginId || pair.packageId !== target.packageId || pair.role !== target.role) throw Error(`the component describes ${pair.pluginId}`)
        const sealed = !(statSync(join(source, '🧰️framework')).mode & 0o200)
        const drift = sealed ? [] : stage.settleComponentDescriptorV1(source, target, {profile: mode, directory: scratch}, {jsonBytes, packBytes}, 'write')
        if (keep) keepModel(target, image, scratch, pair.semanticSha256, stamp)
        if (keep && localModel(target) !== 'current') throw Error('the packed model does not verify')
        save({}, {[target.pluginId]: {descriptor: drift.length ? 'rewritten' : 'unchanged', semanticSha256: pair.semanticSha256, source: stamp}})
        packed.push({target, image})
      } catch (error) {
        console.error(`${target.pluginId}: ${error.message}`)
        save({}, {[target.pluginId]: {descriptor: error.message, image, source: stamp}})
        process.exitCode = 1
      }
      rmSync(scratch, {recursive: true, force: true})
    }
    mirror(pass.targets, outputs)
    if (status === 'stopped' || String(status).startsWith('signal')) { process.exitCode = 1; return }
    for (const {target, image} of packed) {
      const built = join(own, 'b', pass.target, mode, 'build'), mine = packed.length === pass.targets.length ? owned : new Set()
      if (existsSync(built)) for (const name of readdirSync(built)) if (removable({platform: pass.target, componentPlatform: pass.target, name, ownPackage: target.packageName, owned: mine})) rmSync(join(built, name), {recursive: true, force: true})
      rmSync(image, {force: true})
    }
  }
  if (keep) console.log(`location manifest of every local model: ${join(local, locationName)}`)
}

const descriptors = wanted => describeAll(wanted, false)
const localModels = wanted => describeAll(wanted, true)

const [command = 'dry-run', ...rest] = process.argv.slice(2)
const size = Number(rest.find(argument => argument.startsWith('--group='))?.slice(8) ?? 4)
const again = rest.includes('--again')
const wanted = rest.filter(argument => !argument.startsWith('--'))
/** 📤️ Writes the described pair of every current local model into the live tree, where the live file is still the one the source holds (the source may be write-protected and is never written). */
function settle() {
  const stamp = sourceStamp(), written = [], kept = []
  for (const id of readdirSync(local)) {
    const label = localLabel(id)
    if (label.source !== stamp || !label.location) continue
    const owner = dirname(dirname(dirname(label.location.cratePath)))
    for (const name of ['🔣️.json', '🛂️.descriptor.semio']) {
      const path = join(owner, name), described = bytesOf(join(label.location.root, name)), held = bytesOf(join(source, path)), live = bytesOf(join(root, path))
      if (described === undefined || same(live, described)) continue
      if (!same(live, held)) { kept.push(path); continue }
      writeFileSync(join(root, path), described)
      written.push(path)
    }
  }
  for (const path of written) console.log(`written ${path}`)
  for (const path of kept) console.log(`left as it is, the live file changed since the source was taken: ${path}`)
  console.log(`${written.length} files written into the live tree, ${kept.length} left, of the models of source ${stamp}`)
}

const commands = {reserve, settle, 'dry-run': dryRun, missing, prepare: prepareCopy, units, estimate, publish, descriptors, local: localModels}
if (!Object.hasOwn(commands, command) || !Number.isInteger(size) || size < 1) throw Error(`Usage: ${Object.keys(commands).join(' | ')} [--group=<n>] [plugin …]`)
await commands[command](wanted, size)
