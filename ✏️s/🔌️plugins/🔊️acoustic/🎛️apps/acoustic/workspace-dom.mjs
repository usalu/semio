const identityAttributes = [
  "id", "data-pane", "data-fold", "data-path", "data-select", "data-preset",
  "data-preview-point", "data-action", "data-mix-key", "data-orbit", "data-drag",
  "data-language", "data-language-select", "data-stl-units", "data-stl-encoding",
];
const actionDetails = ["data-step", "data-band"];

function identity(node) {
  if (node.nodeType !== 1) return null;
  if (node.localName === "option") return node.getAttribute("value");
  const parts = identityAttributes.filter(name => node.hasAttribute(name));
  if (parts.includes("data-action")) parts.push(...actionDetails.filter(name => node.hasAttribute(name)));
  return parts.length ? JSON.stringify(parts.map(name => [name, node.getAttribute(name)])) : null;
}

function compatible(current, next) {
  return current.nodeType === next.nodeType && current.nodeName === next.nodeName &&
    current.namespaceURI === next.namespaceURI && identity(current) === identity(next);
}

function updateNode(current, next) {
  if (current.nodeType !== 1) {
    if (current.nodeValue !== next.nodeValue) current.nodeValue = next.nodeValue;
    return;
  }
  for (const name of current.getAttributeNames()) {
    if (!next.hasAttribute(name) && !(name === "open" && current.hasAttribute("data-fold"))) current.removeAttribute(name);
  }
  for (const attribute of next.attributes) {
    if (current.getAttribute(attribute.name) !== attribute.value) {
      current.setAttributeNS(attribute.namespaceURI, attribute.name, attribute.value);
    }
  }
  if (!next.hasAttribute("data-managed-content")) updateChildren(current, next);
  if (current.localName === "input") {
    if (next.hasAttribute("value") && current.value !== next.value) current.value = next.value;
    if (current.checked !== next.checked) current.checked = next.checked;
  } else if (current.localName === "select" && current.value !== next.value) {
    current.value = next.value;
  }
}

function updateChildren(parent, incoming) {
  const desired = Array.from(incoming.childNodes);
  const known = new Set(desired.map(identity).filter(key => key !== null));
  let current = parent.firstChild;
  for (const next of desired) {
    while (current && !compatible(current, next) && identity(current) !== null && !known.has(identity(current))) {
      const removed = current;
      current = current.nextSibling;
      removed.remove();
    }
    if (!current || !compatible(current, next)) {
      let match = identity(next) === null ? null : current?.nextSibling;
      while (match && !compatible(match, next)) match = match.nextSibling;
      if (!match) {
        parent.insertBefore(next.cloneNode(true), current);
        continue;
      }
      parent.insertBefore(match, current);
      current = match;
    }
    updateNode(current, next);
    current = current.nextSibling;
  }
  while (current) {
    const removed = current;
    current = current.nextSibling;
    removed.remove();
  }
}

/** 🎛️ Moves focus before a running or settled job disables its active control. */
export function updateJobButtons(start, cancel, startEnabled, cancelEnabled) {
  const active = (start ?? cancel)?.ownerDocument?.activeElement;
  const destination = active === start && !startEnabled && cancelEnabled ? cancel :
    active === cancel && !cancelEnabled && startEnabled ? start : null;
  if (destination) {
    destination.disabled = false;
    destination.focus();
  }
  if (start) start.disabled = !startEnabled;
  if (cancel) cancel.disabled = !cancelEnabled;
}

/** 🪟 Updates the workspace while keeping surviving controls attached. */
export function updateMarkup(root, markup) {
  if (!root.firstChild) {
    root.innerHTML = markup;
    return;
  }
  const template = root.ownerDocument.createElement("template");
  template.innerHTML = markup;
  updateChildren(root, template.content);
}
