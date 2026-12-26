// 🗓️ The order of work of a model wave, apart from how a package is built: a stopped build is repeated once at once, a second stop retries at the end. test-wave.mjs runs it with made-up builds.
export const boundary = '|'

export async function runWave({order, build, note, atBoundary = async () => {}, between = async () => {}}) {
  const queue = order.map(plugin => ({plugin, atEnd: false, repeated: false}))
  const results = {}
  let done = 0
  const total = order.filter(plugin => plugin !== boundary).length
  while (queue.length) {
    const item = queue.shift(), {plugin} = item
    if (plugin === boundary) { await atBoundary(); continue }
    await between()
    const at = `${done + 1}/${total} ${plugin}`
    const attempt = () => build({plugin, remaining: queue.map(next => next.plugin)})
    let outcome = await attempt()
    if (outcome.kind === 'stopped' && !item.repeated) {
      note(`${at} STOPPED ${outcome.detail}; repeating it once`)
      item.repeated = true
      outcome = await attempt()
    }
    if (outcome.kind === 'stopped' && !item.atEnd) {
      note(`${at} retry at the end: ${outcome.detail}`)
      // the end of its own group: a lean package is repeated before the boundary
      const end = queue.findIndex(next => next.plugin === boundary)
      queue.splice(end < 0 ? queue.length : end, 0, {...item, atEnd: true})
      continue
    }
    done++
    results[plugin] = outcome.kind
    note(`${at} ${outcome.kind === 'ok' ? 'ok' : `ERROR ${outcome.kind === 'error' ? '' : `${outcome.kind} again: `}`}${outcome.detail}`)
    if (outcome.fatal) break
  }
  return results
}
