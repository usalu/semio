const fs = require('fs');
const assert = require('assert');
const parser = require('@babel/parser');
const ts = require('typescript');
const { JSDOM } = require('jsdom');
const dom = new JSDOM('<!doctype html><html><body></body></html>', { url: 'https://example.test' });
Object.assign(global, { window: dom.window, document: dom.window.document, HTMLElement: dom.window.HTMLElement, HTMLInputElement: dom.window.HTMLInputElement, HTMLTextAreaElement: dom.window.HTMLTextAreaElement, IS_REACT_ACT_ENVIRONMENT: true });
const React = require('react');
const { render, fireEvent, cleanup } = require('@testing-library/react');
const source = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx', 'utf8');
const ast = parser.parse(source, { sourceType: 'module', plugins: ['typescript', 'jsx'] });
const node = ast.program.body.find(node => node.type === 'FunctionDeclaration' && node.id.name === 'TableView');
const rules = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/🟦️.ts','utf8');
const rulesAst = parser.parse(rules, { sourceType:'module', plugins:['typescript'] });
function rule(name) {
  const entry = rulesAst.program.body.find(node => node.type === 'ExportNamedDeclaration' && node.declaration?.id?.name === name).declaration;
  const compiled = ts.transpileModule(rules.slice(entry.start, entry.end), { compilerOptions:{ target:ts.ScriptTarget.ES2020, module:ts.ModuleKind.None } }).outputText.replace(/^"use strict";\s*/, '');
  return new Function(`${compiled}; return ${name}`)();
}
const scrollRow = rule('tableWindowScrollTopForRowV1');
const scrollCol = rule('tableWindowScrollLeftForColumnV1');
assert.strictEqual(scrollRow(0,20,200,200,1),200);
assert.strictEqual(scrollRow(10,20,200,200,1),180);
assert.strictEqual(scrollCol(10,100,1000,300,1),900);
const sourceFunction = source.slice(node.start, node.end);
const js = ts.transpileModule(sourceFunction, { compilerOptions: { jsx: ts.JsxEmit.React, target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.None } }).outputText.replace(/^"use strict";\s*/, '');
const noop = () => {};
const scope = {
  React, ...React, useRowActionAdmissionV1: () => ({}), useTreeWindowContext: () => ({}), useUiDocumentRevision: () => 1,
  useUiPresenceOverlay: () => ({ byKey: new Map() }), subscribeLeftoverSelectionV1: () => noop, leftoverSelectionOverlayV1: () => null,
  subscribeInteractionSelectionV1: () => noop, interactionDomainSelectionV1: () => null, GuestDocumentWindowContext: React.createContext(null),
  treeRowHeightPx: 24, TABLE_COLUMN_WINDOW_WIDTH_PX: 100, tableWindowColumnTemplate: (columns, actions, leading, trailing, fixed) => [...Array(columns)].flatMap((_, i) => [...(i === fixed && leading ? [`${leading*100}px`] : []), '100px']).join(' '),
  useLabel: () => '', tableWindowViewportCapRowsV1: () => null, useTreeWindowObserver: noop, treeWindowPathOf: (_, key) => key,
  tableCellPickV1: () => null, treePickIntentInputV1: (merge, targets) => ({ merge, targets: JSON.stringify(targets) }), interactionMergeFromModifiers: () => 'replace',
  nodeDomId: (_, record) => record.key, treeWindowDomAttributes: () => ({}), layoutSpecStyle: () => ({}), activityBorderClass: () => '', cn: (...args) => args.filter(Boolean).join(' '),
  leftoverItemSelectedV1: () => false, tableWindowScrollLeftForColumnV1: (_, __, current) => current, tableWindowScrollTopForRowV1: (_, __, current) => current,
};
const TableView = new Function('scope', `with(scope) { ${js}; return TableView; }`)(scope);
const columns = ['A', 'AE', 'AF'];
const rows = [0,20,21].map((row, i) => ({ id: i+1, key: `row-${row}`, component: { type:'tableRow', cells:['fixed','middle','end'], cellIds:[0,30,31].map(col => `r${row}c${col}`), rowActions:[] }, children:[] }));
const record = { id:0,key:'grid', component:{ type:'table',label:'Sheet1',columns,window:{total:100,offset:20,rowExtent:'standard'},columnWindow:{total:100,offset:30,rowExtent:'standard'},frozenRows:1,frozenColumns:1,interactionDomain:'cells',granularity:'cell' }, children:[1,2,3], bindings:[{trigger:'activate'}], layout:{}, activity:'idle' };
const state = { nodes: new Map(rows.map(row => [row.id,row])) };
const intents=[];
const store={getState:()=>state, buildIntent:(_record,_binding,input)=>({input})};
const view=render(React.createElement(TableView,{store,record,context:{store,onIntent:intent=>intents.push(intent)}}));
const rendered=[...view.container.querySelectorAll('[data-table-row-index]')];
assert.deepStrictEqual(rendered.map(row=>row.dataset.tableRowIndex),['0','20','21']);
assert.deepStrictEqual(rendered.map(row=>row.getAttribute('aria-rowindex')),['2','22','23']);
assert.deepStrictEqual([...rendered[1].querySelectorAll('[data-table-column-index]')].map(cell=>cell.getAttribute('aria-colindex')),['1','31','32']);
assert.deepStrictEqual([...rendered[1].querySelectorAll('[data-table-column-index]')].map(cell=>cell.dataset.tableColumnIndex),['0','30','31']);
assert.strictEqual(rendered[0].style.position,'sticky');
assert.strictEqual(rendered[1].querySelector('[data-table-column-index="0"]').style.position,'sticky');
fireEvent.mouseDown(rendered[1].querySelector('[data-table-column-index="30"]'),{button:0});
assert.deepStrictEqual(JSON.parse(intents[0].input.targets).map(target=>target.id),['r20c30']);
assert.strictEqual(view.container.querySelector('[data-tree-window-spacer="leading"]').style.height,'456px');
assert.strictEqual(view.container.querySelector('[data-table-column-spacer="leading"]').textContent,'');
const scroller = view.container.querySelector('[data-slot="table-window-scroll"]');
scroller.scrollTop = 500;
scroller.scrollLeft = 600;
const nextRows = [0,25,26].map((row, i) => ({ id: i+1, key: `next-${row}`, component: { type:'tableRow', cells:['fixed','middle','end'], cellIds:[0,40,41].map(col => `r${row}c${col}`), rowActions:[] }, children:[] }));
state.nodes = new Map(nextRows.map(row => [row.id,row]));
const nextRecord = { ...record, component: { ...record.component, window:{total:100,offset:25,rowExtent:'standard'}, columnWindow:{total:100,offset:40,rowExtent:'standard'} } };
view.rerender(React.createElement(TableView,{store,record:nextRecord,context:{store,onIntent:intent=>intents.push(intent)}}));
const nextRendered = [...view.container.querySelectorAll('[data-table-row-index]')];
assert.deepStrictEqual(nextRendered.map(row=>row.dataset.tableRowIndex),['0','25','26']);
assert.deepStrictEqual([...nextRendered[1].querySelectorAll('[data-table-column-index]')].map(cell=>cell.dataset.tableColumnIndex),['0','40','41']);
assert.strictEqual(scroller.scrollTop,500);
assert.strictEqual(scroller.scrollLeft,600);
fireEvent.mouseDown(nextRendered[1].querySelector('[data-table-column-index="40"]'),{button:0});
assert.deepStrictEqual(JSON.parse(intents[1].input.targets).map(target=>target.id),['r25c40']);
const plain = { ...nextRecord, component: { ...nextRecord.component, frozenRows: undefined, frozenColumns: undefined } };
view.rerender(React.createElement(TableView,{store,record:plain,context:{store,onIntent:intent=>intents.push(intent)}}));
assert.deepStrictEqual([...view.container.querySelectorAll('[data-table-row-index]')].map(row=>row.dataset.tableRowIndex),['25','26','27']);
assert.deepStrictEqual([...view.container.querySelectorAll('[data-table-row-index]')][0].querySelectorAll('[data-table-column-index]').length,3);
cleanup();
process.stdout.write('mounted fixed and scrolling bands, logical addresses, sticky styles, spacer and pick passed\n');
