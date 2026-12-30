export async function publishPreparedCanvasCandidateV1(workspace, invocation, control, proof, ports) {
  const identity = ports.requireCut(proof, invocation, control);
  const check = phase => {
    const current = ports.requireCut(proof, invocation, phase);
    if (current.sourceRoot !== identity.sourceRoot || current.sourceDigest !== identity.sourceDigest) throw Error("Prepared Canvas cut changed");
    phase.signal.throwIfAborted();
    return current;
  };
  return ports.withStore(workspace, invocation, control, async (store, phase) => {
    const cut = check(phase);
    const products = ports.cutProducts(store.root, {version: 1, sourceDigest: cut.sourceDigest});
    const trees = ports.trees(products, ports.mode(invocation)).filter(tree => tree.files.length);
    for (const tree of trees) {
      check(phase);
      const files = new Map(tree.files.map(file => [file.name, ports.source(cut.sourceRoot, file.source)]));
      if (files.size !== tree.files.length) throw Error("Duplicate Canvas artifact file");
      await ports.withDestination(workspace, invocation, store, phase, tree.root, async target => {
        check(phase);
        await ports.publish(target, tree.owner, files);
        check(phase);
      });
    }
    check(phase);
  });
}
