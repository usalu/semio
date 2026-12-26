// 🧱️ The unit folders of the wave's build folder: which may be removed after a plugin, and which were compiled again by the next one. test-wave.mjs runs both on a made-up folder.
import {existsSync, readFileSync, readdirSync, rmSync, statSync} from 'node:fs'
import {join} from 'node:path'

/** Only component units (never the host platform with its proc macros and build scripts) of the finished plugin's own packages may go. */
export const removable = ({platform, componentPlatform, name, ownPackage, owned}) => platform === componentPlatform && (name === ownPackage || owned.has(name))

/** "platform/package/hash" of every unit folder with the time its last compile was started. */
export function snapshotUnits(build, platforms, mode) {
  const units = new Map()
  for (const platform of platforms) {
    const folder = join(build, platform, mode, 'build')
    if (!existsSync(folder)) continue
    for (const name of readdirSync(folder)) for (const hash of readdirSync(join(folder, name))) {
      const stamp = join(folder, name, hash, 'fingerprint', 'invoked.timestamp')
      if (existsSync(stamp)) units.set(`${platform}/${name}/${hash}`, statSync(stamp).mtimeMs)
    }
  }
  return units
}

/** The units compiled since `since` that were compiled again, without the packages in `own`; older ones belong to an older source. */
export const recompiled = (before, after, own = new Set(), since = 0) => [...after].filter(([unit, time]) => before.has(unit) && before.get(unit) >= since && before.get(unit) !== time && !own.has(unit.split('/').at(-2))).map(([unit]) => unit)

/** The Cargo profile hash of a unit ("platform/package/hash"), as the digits it is written with; the run of a build script has none. */
export function profileOf(build, mode, unit) {
  const [platform, name, hash] = unit.split('/'), folder = join(build, platform, mode, 'build', name, hash, 'fingerprint')
  if (!existsSync(folder)) return undefined
  for (const file of readdirSync(folder).filter(file => file.endsWith('.json'))) {
    const digits = /"profile":(\d+)/u.exec(readFileSync(join(folder, file), 'utf8'))?.[1]
    if (digits && digits !== '0') return digits
  }
}

/** The component units (never the host platform) that were linked with one of `profiles`; removed when `drop` says so. */
export function unitsOfProfiles(build, mode, componentPlatform, profiles, drop = false) {
  const found = [...snapshotUnits(build, [componentPlatform], mode).keys()].filter(unit => profiles.has(profileOf(build, mode, unit)))
  if (drop) for (const unit of found) { const [platform, name, hash] = unit.split('/'); rmSync(join(build, platform, mode, 'build', name, hash), {recursive: true, force: true}) }
  return found
}
