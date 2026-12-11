# React Utility Roster Parity

React now resolves explicit utility references in their declared order, followed by registry utilities that no window kind references. It omits missing refs and duplicate IDs, matching WGPU. Both the utility bar and keyboard activation use this resolver.

The shared JSON fixture covers sibling ownership, shared references, missing references, duplicate references, orphan ordering and an empty window kind. Before the fix, the exact React resolver failed the canvas row. After the fix, a Node check transpiled and executed the exact React resolver and shortcut target resolver, compared three roster rows with an independently calculated oracle, and passed all 18 window-and-utility shortcut combinations. The product Vitest regression uses the same fixture. These isolated checks do not mount React or exercise browser input.
