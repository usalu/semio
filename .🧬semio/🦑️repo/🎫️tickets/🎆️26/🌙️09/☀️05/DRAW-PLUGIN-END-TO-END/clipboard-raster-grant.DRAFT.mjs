/** 🪪 Stages an in-memory grant; its callers must supply actor-owned capabilities. */
export function createClipboardRasterGrant({source, entry, destination, operation, roots, isCurrent, isKnown, verifyChains}) {
  if (!source || !entry || !destination || !operation || !Array.isArray(roots) || !roots.length || roots.length > 1024) throw Error("clipboard.grant.input");
  const pinned = Object.freeze(roots.map(({version, root, size, pages}) => Object.freeze({version, root, size, pages})));
  if (new Set(pinned.map(x => x.root)).size !== pinned.length) throw Error("clipboard.grant.duplicate");
  let used = false;
  const check = (scope, signal) => {
    signal.throwIfAborted();
    if (used || scope.source !== source || scope.entry !== entry || scope.destination !== destination || scope.operation !== operation || !isCurrent(scope) || !pinned.every(root => isKnown(source, root))) throw Error("clipboard.grant.retired");
  };
  return Object.freeze({
    async publish(scope, signal, commit) {
      check(scope, signal);
      await verifyChains(pinned, signal, () => check(scope, signal));
      check(scope, signal);
      used = true;
      return commit(pinned);
    },
  });
}
