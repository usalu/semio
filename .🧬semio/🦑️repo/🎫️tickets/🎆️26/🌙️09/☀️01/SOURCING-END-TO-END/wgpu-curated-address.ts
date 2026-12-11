import { strict as assert } from "node:assert";
export type CuratedProjectionNode = { key: string; role: string; rect?: number[]; valueNow?: number; valueMin?: number; valueMax?: number };
export type CuratedProjectionWindow = { windowId: string; nodes: CuratedProjectionNode[] };
/** 🪪️ Resolves exactly one live row/column control from the published WGPU projection. */
export function curatedStepper(windows: CuratedProjectionWindow[], pattern: RegExp, id: string, column: string) {
 const suffix = '.row.' + id + '.' + column + '.stepper';
 const matches = windows.filter(w => pattern.test(w.windowId)).flatMap(w => w.nodes.filter(n => n.role === 'spinbutton' && n.key.endsWith(suffix)).map(node => ({ window: w.windowId, node })));
 assert.equal(matches.length, 1, 'Expected one ' + id + ' ' + column);
 return matches[0]!;
}
