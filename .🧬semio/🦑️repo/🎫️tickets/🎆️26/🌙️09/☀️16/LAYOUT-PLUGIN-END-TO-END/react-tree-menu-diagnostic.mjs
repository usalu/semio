/** 🔎 Records the actual TreeView and shell menu gates without changing their decisions. */
export async function installTreeMenuDiagnostic(page, report) {
  const traces = report.treeMenuDiagnostic = { sources: [], events: [] };
  page.on("console", message => {
    const text = message.text();
    if (text.startsWith("TREE_MENU_TRACE ") && traces.events.length < 50) traces.events.push(text.slice(16));
  });
  const gates = [
    {
      path: "/🗣️Interpreter/🧱️node-tree/🟦️.tsx",
      points: [
        ["if (event.defaultPrevented || !context.requestContextMenu", "console.debug('TREE_MENU_TRACE '+ JSON.stringify({stage:'react-event',prevented:event.defaultPrevented,provider:!!context.requestContextMenu,target:event.target?.id,tag:event.target?.tagName}));\n"],
        ["if (!row || row.disabled || !owner)", "console.debug('TREE_MENU_TRACE '+ JSON.stringify({stage:'tree-owner',dom:rowElement?.id,row:row?.key,disabled:row?.disabled,owner:context.localDocumentOwner?.identity,accepted:!!owner,connected:rootRef.current?.isConnected}));\n"],
        ["if (active() && menu.items.length > 0)", "console.debug('TREE_MENU_TRACE '+ JSON.stringify({stage:'menu-result',active:active(),count:menu.items.length,menu:menu.items.map(item=>item.label),originalEpoch:epoch,currentEpoch:menuEpoch.current,owner:owner.active(),connected:rootRef.current?.isConnected,originalRevision:String(state.revision),revision:String(store.getState().revision),sameRow:store.getState().nodes.get(row.id)===row}));\n"],
      ]
    },
    {
      path: "/🏛️ShellHost/🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx",
      points: [
        ["return plugin.contextMenu(session.instanceId, request, viewState)", "if (request.surface?.kind === 'tree') console.debug('TREE_MENU_TRACE '+ JSON.stringify({stage:'plugin-request',menu:request.menu,surface:request.surface,focused:viewState.focusedWindowId,windows:viewState.windowInstances}));\n"],
      ]
    },
  ];
  await page.route(url => gates.some(gate => decodeURIComponent(url.pathname).endsWith(gate.path)), async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    const gate = gates.find(candidate => path.endsWith(candidate.path));
    const response = await route.fetch();
    let body = await response.text();
    const installed = [];
    for (const [needle, trace] of gate.points) {
      if (body.split(needle).length !== 2) continue;
      body = body.replace(needle, trace + needle);
      installed.push(needle);
    }
    traces.sources.push({ path, installed });
    await route.fulfill({ response, body });
  });
  await page.addInitScript(() => document.addEventListener("contextmenu", event => {
    const row = event.target instanceof Element ? event.target.closest('[role="treeitem"]') : null;
    if (!row) return;
    queueMicrotask(() => console.debug("TREE_MENU_TRACE " + JSON.stringify({
      stage: "dom-context-event", target: row.id, prevented: event.defaultPrevented,
    })));
  }, { capture: true }));
}
