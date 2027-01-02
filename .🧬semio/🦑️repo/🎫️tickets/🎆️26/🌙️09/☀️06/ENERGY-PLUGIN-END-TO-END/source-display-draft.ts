import type {Payload} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";

type Anchor = Readonly<{path?: readonly number[]; payload: Payload}>;
type Part = Readonly<{path: readonly number[]; sourceBytes?: Uint8Array}>;

export function displayAnchors(anchors: readonly Anchor[], nativeSource: boolean, parts?: readonly Part[]): readonly Anchor[] {
  const same = (left: readonly number[], right: readonly number[]) => left.length === right.length && left.every((value, i) => value === right[i]);
  return anchors.map(anchor => {
    const matching = anchor.path === undefined ? [] : parts?.filter(part => same(part.path, anchor.path!)) ?? [];
    const unverified = nativeSource && (anchor.path === undefined || matching.length !== 1 || matching[0]!.sourceBytes !== undefined);
    if (!unverified) return anchor;
    const edges = anchor.payload.edges.map(({id, curve, layer}) => ({id, curve, ...(layer === undefined ? {} : {layer})}));
    return {...anchor, payload: {version: 1, edges}};
  });
}
