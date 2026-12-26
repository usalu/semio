// 🎚️ The Cargo arguments of the descriptor emitter of one tree, with the tree's own profile selectors, one per line: <bun> emitter-args.mjs <tree> <rustc>
import {spawnSync} from 'node:child_process'
import {join, resolve} from 'node:path'

const source = resolve(process.argv[2]), mode = 'prototype'
const load = path => import(join(source, '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library', path))
const [admission, profile] = await Promise.all([load('🏃️process/🦀️cargo/🎟️admission/🟦️.ts'), load('🏗️build/🎚️mode/🦀️profile/🟦️.ts')])
const host = /host: (\S+)/u.exec(spawnSync(process.argv[3], ['-vV'], {encoding: 'utf8'}).stdout)[1]
const manifest = join(source, '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml')
const selectors = admission.cargoProfileConfigurationV1(source, manifest, {version: 1, mode, target: host, producer: 'descriptor-emitter', operation: 'build'})
// EMITTER_SLOW: packages built without optimisation although the profile optimises them, for a smaller compile: the emitter runs once per plugin and these hold no interpreter or compiler code
const slow = (process.env.EMITTER_SLOW ?? 'semio-framework-kernel').split(/\s+/u).filter(Boolean).map(name => `--config=profile.${mode}.package."${name}".opt-level=0`)
console.log([...profile.appendCargoProfileSelectorsV1(['build', '--keep-going', '--locked', '--manifest-path', manifest, '-p', 'semio-plugin-describe', '--bin', 'semio-plugin-describe', '--profile', mode], selectors), ...slow].join('\n'))
