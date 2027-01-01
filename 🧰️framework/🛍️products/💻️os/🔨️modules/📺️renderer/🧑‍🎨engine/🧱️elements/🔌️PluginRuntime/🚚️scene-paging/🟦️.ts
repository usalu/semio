/** 🚚️ Declares the scene page receiver only for concrete window bodies served by this host. */
import { VIEW_CONTEXT_TREE_WINDOWS } from "@semio-tech/framework-manifest/view-state-and-public-invocation";
import { WINDOW_RESOURCE } from "@semio-tech/ui-contract/window-resource";

type TreeRequest = { readonly bodyKey: string; readonly nodeKey: string; readonly offset: number; readonly rows: number };
type PagingView = { readonly treeWindows?: readonly TreeRequest[]; readonly windowInstances?: readonly { readonly id: string; readonly windowKindId: string }[] };
type WindowKind = { readonly id: string; readonly bodyKey: string; readonly surfaceKind: string };

/** 🪟️ Preserves current page requests while adding one capability marker for each served body. */
export function withScenePagingV1<T extends PagingView>(view: T, bodies: readonly string[], evictUnrelated = false): T {
  const keys = [...new Set(bodies.filter(Boolean))];
  if (keys.length === 0 && !view.treeWindows?.some(row => row.nodeKey === WINDOW_RESOURCE.sceneSupportKey)) return view;
  const requests = (view.treeWindows ?? []).filter(row => row.nodeKey !== WINDOW_RESOURCE.sceneSupportKey);
  while (requests.length + keys.length > VIEW_CONTEXT_TREE_WINDOWS && evictUnrelated) {
    const index = requests.findLastIndex(row => !keys.includes(row.bodyKey) && !row.nodeKey.startsWith(WINDOW_RESOURCE.prefix));
    if (index < 0) break;
    requests.splice(index, 1);
  }
  if (requests.length + keys.length > VIEW_CONTEXT_TREE_WINDOWS) throw new Error("scene paging capabilities exceed the view context tree-window capacity");
  return { ...view, treeWindows: [...requests, ...keys.map(bodyKey => ({ bodyKey, nodeKey: WINDOW_RESOURCE.sceneSupportKey, offset: WINDOW_RESOURCE.contentSupportOffset, rows: 0 }))] };
}

/** 🎯️ The action view advertises supported scene kinds belonging to its actual window instances. */
export function withMountedScenePagingV1<T extends PagingView>(view: T, kinds: readonly WindowKind[]): T {
  const mounted = new Set((view.windowInstances ?? []).map(window => window.windowKindId));
  const bodies = kinds
    .filter(kind => mounted.has(kind.id) && ["world-3d", "canvas-2d", "board-2d", "paint-2d", "text-editor"].includes(kind.surfaceKind))
    .map(kind => kind.bodyKey);
  return withScenePagingV1(view, bodies);
}
