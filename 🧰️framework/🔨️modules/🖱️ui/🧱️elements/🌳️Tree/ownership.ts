const treeSelector = '[role="tree"]';

/** 🌳️ Limit navigation and interactions to the nearest tree, including standalone row groups. */
export function treeOwns(root: Element, element: Element): boolean {
  return root.contains(element) && (element.closest(treeSelector) ?? root) === root;
}

/** 🪟️ Resolve an authored row or control locally when multiple editor windows use the same IDs. */
export function treeElementById(root: HTMLElement, id: string): HTMLElement | null {
  const first = root.ownerDocument.getElementById(id);
  if (first && treeOwns(root, first)) return first;
  for (const element of root.querySelectorAll<HTMLElement>("[id]")) {
    if (element.id === id && treeOwns(root, element)) return element;
  }
  return null;
}
