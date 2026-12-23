import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { isDeepStrictEqual } from 'node:util'

const same = (read, expected) => state => isDeepStrictEqual(read(state), expected(state))
const field = (name, value) => state => isDeepStrictEqual(state[name], value)
const entry = (name, key, value) => state => isDeepStrictEqual(state[name]?.[key], value)
const absent = (name, key) => state => state[name]?.[key] === undefined || state[name][key] === null
const HOST_OWNED = 'shell.host-owned'

const windowId = state => state.activeWindowId ?? state.observedWindows?.[0]?.windowId ?? state.extraWindows[0]?.windowId
const windowKind = state => state.extraWindows[0]?.kind ?? state.observedWindows?.[0]?.kind ?? windowId(state)
const pluginId = state => state.activeSession?.pluginId ?? state.loadedPlugins[0]?.pluginId
const conflictId = state => state.conflicts[0]?.conflictId
const inferenceDocument = state => Object.keys(state.inferencePortByDocument)[0]
const onWindow = build => state => { const id = windowId(state); return id && build(id) }

const notice = { message: 'ui-live', kind: 'info', expiresAtMs: null }
const toggled = state => state.uiAppearance === 'dark' ? 'light' : 'dark'

const FIELD_OF = { 'ui.shell.setLayout': 'shellLayout', 'ui.window.setExtraWindows': 'extraWindows' }

export const CASES = [
  ['ui.locale.set', () => ({ locale: 'de' }), () => field('uiLocale', 'de')],
  ['ui.theme.set', state => ({ themeId: state.uiThemeId ?? 'semio' }), args => field('uiThemeId', args.themeId)],
  ['ui.appearance.set', state => ({ appearance: toggled(state) }), args => field('uiAppearance', args.appearance)],
  ['ui.layout.set', state => ({ layout: state.uiLayout === 'tablet' ? 'desktop' : 'tablet' }), args => field('uiLayout', args.layout)],
  ['ui.terminology.set', state => ({ terminology: state.uiTerminology ?? 'professional' }), args => field('uiTerminology', args.terminology)],
  ['ui.revealDelay.set', () => ({ delayMs: 750 }), () => field('operationRevealDelayMs', 750)],
  ['ui.keybinding.set', state => state.observedKeybindings?.[0] && { controlId: state.observedKeybindings[0].controlId, keys: 'ctrl+alt+shift+9' }, args => entry('keybindingOverrides', args.controlId, args.keys)],
  ['ui.keybinding.reset', state => state.observedKeybindings?.[0] && { controlId: state.observedKeybindings[0].controlId }, args => absent('keybindingOverrides', args.controlId)],
  ['shell.panelToggle', () => ({ anchor: 'top-left', visible: true }), () => state => state.panelsVisible['top-left'] === true],
  ['ui.panel.setSize', () => ({ anchor: 'top-left', size: 320 }), () => state => state.panelsSize['top-left'] === 320],
  ['shell.panel.tab', state => ({ anchor: 'top-left', path: state.panelsPath['top-left'] }), args => state => isDeepStrictEqual(state.panelsPath['top-left'], args.path)],
  ['ui.panel.setPathMemory', () => ({ panelKey: 'ui-live', path: 'leaf' }), () => entry('panelPathMemory', 'ui-live', 'leaf')],
  ['ui.tree.setOpenState', () => ({ treeId: 'ui-live', open: true }), () => entry('treeOpenStates', 'ui-live', true)],
  ['ui.dock.setOverride', state => ({ dock: state.dockOverride }), args => field('dockOverride', args.dock)],
  ['ui.dock.hydrate', state => ({ dock: { dock: state.dockOverride, panelsVisible: state.panelsVisible } }), args => field('panelsVisible', args.dock.panelsVisible)],
  ['ui.window.focus', onWindow(id => ({ windowId: id })), args => field('activeWindowId', args.windowId)],
  ['ui.window.setTitle', onWindow(id => ({ windowId: id, title: 'ui-live' })), args => entry('windowTitlesById', args.windowId, 'ui-live')],
  ['ui.window.setIcon', onWindow(id => ({ windowId: id, icon: 'wrench' })), args => entry('windowIconsById', args.windowId, 'wrench')],
  ['ui.window.setActiveUtility', onWindow(id => ({ windowId: id, utilityId: null })), args => state => !state.activeUtilityByWindow[args.windowId]],
  ['ui.window.setExtraWindows', state => windowKind(state) && { windows: [...state.extraWindows, { windowId: 'ui-live-window', kind: windowKind(state), params: { title: 'ui-live' } }] }, () => state => state.extraWindows.some(window => window.windowId === 'ui-live-window')],
  ['ui.shell.setLayout', state => state.shellLayout && { layout: state.shellLayout }, args => field('shellLayout', args.layout)],
  ['ui.tool.setActive', () => ({ toolId: null }), () => field('activeToolId', null)],
  ['shell.action.fold', onWindow(id => ({ windowId: id, folded: true })), args => entry('actionPaneFoldedByWindow', args.windowId, true)],
  ['shell.action.expand', onWindow(id => ({ windowId: id, actionId: 'ui-live' })), args => entry('actionPaneExpandedByWindow', args.windowId, 'ui-live')],
  ['shell.action.stageArg', onWindow(id => ({ windowId: id, actionId: 'ui-live', argId: 'value', value: 1 })), args => state => state.stagedActionArgs[args.windowId]?.['ui-live']?.value === 1],
  ['shell.action.reset', onWindow(id => ({ windowId: id, actionId: 'ui-live' })), args => state => state.stagedActionArgs[args.windowId]?.['ui-live'] === undefined],
  ['ui.command.expand', () => ({ commandId: 'os.setLocale' }), () => field('commandPanelExpanded', 'os.setLocale')],
  ['ui.command.stageArg', () => ({ commandId: 'os.setLocale', argId: 'locale', value: 'en' }), () => state => state.stagedCommandArgs['os.setLocale']?.locale === 'en'],
  ['ui.command.reset', () => ({ commandId: 'os.setLocale' }), () => absent('stagedCommandArgs', 'os.setLocale')],
  ['ui.app.setLabelOverride', state => state.activeSession && { appId: state.activeSession.appId, labelKey: process.env.SEMIO_LABEL_KEY ?? 'windowKind.note-composite', value: 'ui-live' }, args => state => state.appLabelsOverlay[args.appId]?.[args.labelKey] === 'ui-live'],
  ['ui.example.setActive', state => (process.env.SEMIO_EXAMPLE_ID ?? state.activeExampleId) && { exampleId: process.env.SEMIO_EXAMPLE_ID ?? state.activeExampleId }, args => field('activeExampleId', args.exampleId)],
  ['ui.mobile.setPanelVisible', () => ({ visible: true }), () => field('mobilePanelVisible', true)],
  ['ui.mobile.setPanelPath', state => ({ path: state.mobilePanelPath }), args => field('mobilePanelPath', args.path)],
  ['ui.search.setOpen', () => ({ open: true }), () => field('searchOpen', true)],
  ['ui.find.setOpen', () => ({ open: true }), () => field('findOpen', true)],
  ['ui.introduction.autoStart', () => ({ key: 'ui-live' }), () => state => state.introductionAutoStartedKeys.includes('ui-live')],
  ['ui.introduction.setStep', () => ({ stepIndex: 0 }), () => field('introductionStepIndex', 0)],
  ['ui.introduction.completeInteraction', () => ({ interactionIndex: 0 }), () => state => state.introductionCompletedInteractions.includes(0)],
  ['ui.dialog.open', () => ({ dialogId: process.env.SEMIO_DIALOG_ID ?? 'finalizeHistoryEdit', seedArgs: null }), args => state => state.dialogStack.some(dialog => dialog.dialogId === args.dialogId)],
  ['ui.dialog.close', () => ({ dialogId: null }), () => field('dialogStack', [])],
  ['ui.notice.show', () => ({ notice }), () => state => state.transientNotice?.message === 'ui-live'],
  ['ui.notice.dismiss', () => ({}), () => field('transientNotice', null)],
  ['ui.open.setFocusRole', () => ({ role: 'editor' }), () => field('openWithFocusRole', 'editor')],
  ['ui.tutorial.setActive', () => process.env.SEMIO_TUTORIAL_ID ? { tutorialId: process.env.SEMIO_TUTORIAL_ID } : { tutorialId: null }, args => field('activeTutorialId', args.tutorialId)],
  ['ui.driver.setDraft', () => ({ draft: null }), () => field('uiDriverDraft', null)],
  ['ui.theme.setDraft', () => ({ draft: null }), () => field('uiThemeDraft', null)],
  ['sync.setBackboneUri', state => ({ uri: state.syncBackboneUri }), args => field('syncBackboneUri', args.uri)],
  ['sync.setCardKind', () => ({ kind: 'folder' }), () => field('syncCardKind', 'folder')],
  ['sync.setDraftPath', () => ({ path: 'ui-live' }), () => field('syncDraftPath', 'ui-live')],
  ['merge.setPolicy', () => ({ policy: 'Vigilant' }), () => field('mergePolicy', 'Vigilant')],
  ['merge.selectConflict', state => ({ conflictId: conflictId(state) ?? null }), args => field('selectedConflictId', args.conflictId)],
  ['merge.resolveConflict', state => conflictId(state) && { conflictId: conflictId(state), accept: false }, args => state => !state.conflicts.some(conflict => conflict.conflictId === args.conflictId)],
  ['plugin.setSessionError', () => ({ error: 'ui-live' }), () => field('sessionError', 'ui-live')],
  ['plugin.setStatus', state => pluginId(state) && { pluginId: pluginId(state), status: { kind: 'open' } }, args => state => state.pluginStatusById[args.pluginId]?.kind === 'open'],
  ['plugin.setSupervisorState', state => pluginId(state) && { pluginId: pluginId(state), state: { healthy: true, restartCount: 0, lastSignalMs: null } }, args => state => state.pluginSupervisorById[args.pluginId]?.healthy === true],
  ['plugin.register', state => pluginId(state) && { plugin: { pluginId: pluginId(state), moduleUrl: '', label: null } }, args => state => state.loadedPlugins.some(plugin => plugin.pluginId === args.plugin.pluginId)],
  ['plugin.setActiveSession', state => state.activeSession && { session: state.activeSession }, args => field('activeSession', args.session)],
  ['host.setOpeningPreference', state => { const [role, dialectId] = Object.entries(state.openingPreferences)[0] ?? []; return role && { role, dialectId } }, args => entry('openingPreferences', args.role, args.dialectId)],
  ['inference.clearDocumentPort', state => inferenceDocument(state) && { documentId: inferenceDocument(state) }, args => absent('inferencePortByDocument', args.documentId)],
  ['sync.setDocumentStatus', () => ({ documentId: 'ui-live', status: { kind: 'clean' } }), HOST_OWNED],
  ['inference.setDocumentPort', () => ({ documentId: 'ui-live', port: { owner: 'ui-live', serviceId: 'ui-live', payload: {} } }), HOST_OWNED],
  ['merge.setConflicts', () => ({ conflicts: [] }), HOST_OWNED],
  ['host.setStorageScope', () => ({ scope: 'memory' }), HOST_OWNED],
  ['ui.dock.reset', () => ({}), () => field('dockOverride', null)],
  ['plugin.unregister', () => process.env.SEMIO_UNREGISTER_PLUGIN ? { pluginId: process.env.SEMIO_UNREGISTER_PLUGIN } : null, args => state => !state.loadedPlugins.some(plugin => plugin.pluginId === args.pluginId)],
]

/** 👀️ What a person can see of the shell: root attributes, visible text and the values of visible controls. */
export const pageSnapshot = page => page.evaluate(() => {
  const root = document.documentElement
  const lines = [...root.attributes].map(attribute => `html ${attribute.name}=${attribute.value}`)
  lines.push(...document.body.innerText.split('\n').filter(Boolean).map(line => `text ${line}`))
  for (const element of document.querySelectorAll('input, textarea, select')) if (element.getClientRects().length) lines.push(`control ${element.getAttribute('aria-label') ?? element.placeholder}=${element.value}`)
  for (const element of document.querySelectorAll('[role=dialog], [role=alertdialog], [role=status], [role=alert]')) lines.push(`${element.getAttribute('role')} ${element.textContent.slice(0, 120)}`)
  lines.push(`focus ${document.activeElement?.closest('[data-window-id]')?.getAttribute('data-window-id') ?? document.activeElement?.tagName}`)
  return lines
})

export function pageDifference(before, after) {
  const count = lines => lines.reduce((map, line) => map.set(line, (map.get(line) ?? 0) + 1), new Map())
  const [left, right] = [count(before), count(after)]
  const only = (from, other) => [...from].filter(([line, number]) => number > (other.get(line) ?? 0)).map(([line]) => line)
  return { added: only(right, left).slice(0, 8), removed: only(left, right).slice(0, 8) }
}

export async function runCapabilities(client, shell, generated, page) {
  const call = async (name, args) => (await client.callTool({ name, arguments: args })).structuredContent
  const readState = async () => (await call('ui_state', {})).untrusted.content
  const first = await call('ui_state', { includeCommands: true })
  if (first.shell !== 'attached') throw new Error(`ui_state answers from "${first.shell}", not from an attached shell`)
  const listed = first.catalog.commands.map(command => command.id)
  const destructive = new Set(first.catalog.commands.filter(command => command.destructive).map(command => command.id))
  const uncovered = listed.filter(id => !CASES.some(([candidate]) => candidate === id))
  const unknown = CASES.map(([id]) => id).filter(id => !listed.includes(id))
  if (uncovered.length || unknown.length) throw new Error(`case list drifted: uncovered ${uncovered}, unknown ${unknown}`)
  const results = []
  for (const [id, build, expected] of CASES) {
    const args = build(await readState())
    if (!args) { results.push({ id, result: 'no-target' }); continue }
    if (destructive.has(id) && !process.env.SEMIO_APPROVE_DESTRUCTIVE) { results.push({ id, result: 'needs-human-approval' }); continue }
    const before = page && await pageSnapshot(page)
    const pixels = page && await page.screenshot({ animations: 'disabled', caret: 'hide' })
    const answer = await call('ui_command', { command: id, arguments: args })
    if (expected === HOST_OWNED) {
      results.push(answer.details?.fault === HOST_OWNED ? { id, result: 'refused-as-expected' } : { id, result: 'fail', error: answer })
      continue
    }
    if (!answer.ok) { results.push({ id, result: 'fail', error: { code: answer.code, message: answer.message, details: answer.details } }); continue }
    const check = expected(args)
    let state
    for (const deadline = Date.now() + 10000; ;) {
      state = await readState()
      if (check(state) || Date.now() > deadline) break
      await delay(200)
    }
    const seen = page ? { page: { ...pageDifference(before, await pageSnapshot(page)), pixels: pixels.equals(await page.screenshot({ animations: 'disabled', caret: 'hide' })) ? 'same' : 'changed' } } : {}
    results.push(check(state) ? { id, result: 'pass', args, ...seen } : { id, result: 'fail', error: 'the field did not read back', args, got: state[FIELD_OF[id] ?? ''], ...seen })
  }
  mkdirSync(generated, { recursive: true })
  writeFileSync(join(generated, `ui-live-${shell}.json`), JSON.stringify(results, null, 2))
  for (const row of results) console.log(`${row.result.padEnd(20)} ${row.id}${row.error ? ` ${JSON.stringify(row.error)}` : ''}`)
  const failed = results.filter(row => row.result === 'fail').length
  console.log(`${shell}: ${results.length} capabilities, ${failed} failed, ${results.filter(row => row.result === 'no-target').length} without a target, ${results.filter(row => row.result === 'needs-human-approval').length} left out (SEMIO_APPROVE_DESTRUCTIVE runs them; a person approves each in the shell)`)
  if (failed) process.exitCode = 1
}
