/** 🧭️ Public window and Artifact controls used by the CAD acceptance case. */
export const actionsToggleSelector = '[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"]';
export const artifactDockSelector = '[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]';
export const objectMaterialSelector = '[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.inspection"] :is([data-slot="select-trigger"][role="combobox"], select)[data-ui-node-key="cad-play-inspector.object.material.select"]';
export const jsonExportSelector = '[data-slot="window-engagement-overlay"] [data-slot="window-action-pane"] [role="treeitem"][id="catalogue.saveCurrent.json"]';
export const artifactRowSelector = key => `[role="treeitem"][id=${JSON.stringify(`panel:framework.panel.artifact/${key}`)}]`;
export const artifactObjectRowSelector = key => `[role="treeitem"][id^="panel:framework.panel.artifact/"][data-ui-node-key=${JSON.stringify(key)}]`;
export const selectChoiceSelector = (listId, value) => `[role="listbox"][id=${JSON.stringify(listId)}] [role="option"][data-slot="select-item"][data-value=${JSON.stringify(value)}]`;
export const interactiveInRow = 'button, a[href], input, select, textarea, [role="button"], [role="menuitem"]';
export const drawingViewport = ".semio-world-3d-host[data-engagement-viewport]";

/** 🖱️ Confirms successful pointer activation with the previously intercepting dock open. */
export function foldClearedArtifact(attempts) {
  return attempts.some(attempt => attempt.artifactOpen && attempt.route === "pointer" && attempt.expanded);
}

/** 🧱️ Records which elements occupy the painted control at the usual pointer positions. */
export function controlPointerHits(control) {
  const document = control.ownerDocument;
  const bounds = element => {
    const { left, top, width, height } = element.getBoundingClientRect();
    return { left, top, width, height };
  };
  const describe = element => ({
    tag: element.tagName,
    id: element.id || null,
    slot: element.getAttribute("data-slot"),
  });
  const measure = element => {
    if (!element) return null;
    const style = document.defaultView.getComputedStyle(element);
    return { ...describe(element), bounds: bounds(element), position: style.position, zIndex: style.zIndex };
  };
  const composedOwners = element => {
    const owners = [];
    for (let depth = 0; element && depth < 40; depth++) {
      owners.push(element);
      element = element.assignedSlot ?? element.parentElement ?? element.getRootNode()?.host ?? null;
    }
    return owners;
  };
  const controlOwners = composedOwners(control);
  const ownsHit = element => control.contains(element) || composedOwners(element).includes(control);
  const overlay = controlOwners.find(element => element.matches('[data-slot="window-engagement-overlay"]'));
  const shell = controlOwners.find(element => element.matches(".semio-scope"));
  const layout = controlOwners.find(element => element.matches('[data-slot="layout"]'));
  const measurePanel = panel => ({
    ...measure(panel), anchor: panel.getAttribute("data-anchor"), activeTab: panel.getAttribute("data-active-tab-id"),
    visible: panel.getAttribute("data-panel-visible"), hosted: panel.getAttribute("data-panel-chrome-hosted"),
  });
  const blockers = new Map();
  const { left, top, width, height } = bounds(control);
  const hits = [0.5, 0.25, 0.75].map(fraction => {
    const point = { x: Math.round(left + width * fraction), y: Math.round(top + height / 2) };
    const elements = document.elementsFromPoint(point.x, point.y);
    const foremost = elements[0];
    if (foremost && !ownsHit(foremost)) {
      const owners = composedOwners(foremost);
      const panel = owners.find(element => element.matches('[data-slot="panel"]'));
      const peerToggle = owners.find(element => element.matches('[data-slot="window-pane-chrome-toggle"]'));
      const peerPane = owners.find(element => element.matches('[data-level="pane"][data-anchor]'));
      const key = panel ?? peerToggle ?? foremost;
      if (!blockers.has(key)) blockers.set(key, {
        owners: owners.filter((element, index) => index === 0 || element.hasAttribute("data-slot") || !!element.id).slice(0, 8).map(describe),
        panel: panel ? measurePanel(panel) : null,
        panelBody: measure(owners.find(element => element.matches('[data-slot="panel-body-stack"]'))),
        peerToggle: measure(peerToggle),
        peerPane: peerPane ? { ...measure(peerPane), inset: { left: peerPane.style.left || null, top: peerPane.style.top || null } } : null,
        sharesShell: shell ? owners.includes(shell) : null,
      });
    }
    const stack = elements.slice(0, 7).map(element => ({
      ...describe(element),
      slot: element.closest("[data-slot]")?.getAttribute("data-slot") ?? null,
      pointerEvents: document.defaultView.getComputedStyle(element).pointerEvents,
      ownsHit: ownsHit(element),
    }));
    return { point, stack };
  });
  const geometry = {
    host: measure(controlOwners.find(element => element.matches('[data-slot="window-body"]'))),
    layout: measure(layout),
    docks: layout ? [...layout.querySelectorAll('[data-slot="panel"][data-panel-visible="true"]')].slice(0, 8).map(measurePanel) : [],
    bands: layout ? [...layout.querySelectorAll(":scope > [data-layout-band]")].slice(0, 4)
      .map(band => ({ ...measure(band), edge: band.getAttribute("data-layout-band") })) : [],
    overlay: overlay ? {
      ...measure(overlay), anchor: overlay.getAttribute("data-anchor"), folded: overlay.getAttribute("data-folded"),
      expanded: overlay.getAttribute("data-expanded"),
      reserves: { inline: overlay.getAttribute("data-safe-area-inline"), block: overlay.getAttribute("data-safe-area-block") },
      inset: { left: overlay.style.left || null, top: overlay.style.top || null },
    } : null,
    blockers: [...blockers.values()],
  };
  return { id: control.id, expanded: control.getAttribute("aria-expanded"), bounds: { left, top, width, height }, geometry, hits };
}

/** 🎛️ Samples only the visible engagement surface, including its canvas event wrapper. */
export function planePickHit(host, fractions) {
  const document = host.ownerDocument;
  const { left, top, width, height } = host.getBoundingClientRect();
  const { innerWidth, innerHeight } = document.defaultView;
  const hits = fractions.map(([fx, fy]) => {
    const x = Math.round(left + width * fx), y = Math.round(top + height * fy);
    const visible = width > 0 && height > 0 && x >= Math.max(0, left) && x < Math.min(innerWidth, left + width) && y >= Math.max(0, top) && y < Math.min(innerHeight, top + height);
    const hit = visible ? document.elementFromPoint(x, y) : null;
    const inside = hit?.closest("[data-engagement-viewport]") === host;
    const control = Boolean(hit?.closest('button, a[href], input, select, textarea, [role="button"], [role="menu"], [data-canvas-outline], [data-shell-fault-boundary]'));
    return { x, y, target: hit?.tagName ?? null, slot: hit?.closest("[data-slot]")?.getAttribute("data-slot") ?? null, inside, control, eligible: inside && !control };
  });
  const match = hits.find(hit => hit.eligible);
  return { point: match ? { x: match.x, y: match.y, target: match.target, slot: match.slot } : null, hits };
}

/** 🎯️ Finds a real pointer point on a row without hitting an embedded action. */
export function treeRowPoint(row, interactive) {
  const { left, top, width, height } = row.getBoundingClientRect();
  for (const fraction of [0.35, 0.55, 0.18, 0.7, 0.05]) {
    const x = Math.round(left + width * fraction), y = Math.round(top + height / 2);
    const hit = row.ownerDocument.elementFromPoint(x, y);
    if (hit?.closest('[role="treeitem"]') === row && !row.contains(hit.closest(interactive))) return { x, y };
  }
  return null;
}
