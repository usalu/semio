import { test, expect } from 'bun:test';
import { readFileSync } from 'node:fs';
import ts from 'typescript';
import { RESTOCK_KINDS,RESTOCK_WORDS } from './wgpu-restock-acceptance.ts';

test('Restock roster matches the authored React journey and both localized names',()=>{
 const path=new URL('./journey-editing.ts',import.meta.url),file=ts.createSourceFile(path.pathname,readFileSync(path,'utf8'),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 const declarations=file.statements.filter(ts.isVariableStatement).flatMap(s=>s.declarationList.declarations);const row=declarations.find(d=>ts.isIdentifier(d.name)&&d.name.text==='MODULE_KINDS');
 if(!row?.initializer||!ts.isArrayLiteralExpression(row.initializer))throw Error('missing React module roster');
 expect(RESTOCK_KINDS).toEqual(row.initializer.elements.map(e=>{if(!ts.isStringLiteral(e))throw Error('nonliteral roster');return e.text}));
 expect(RESTOCK_WORDS.en).toEqual({example:'Example',none:'No example',restock:'Restock From Catalogue'});expect(RESTOCK_WORDS.de).toEqual({example:'Beispiel',none:'Kein Beispiel',restock:'Bestand aus Katalog'});
});

test('isolated Restock participates in each managed verdict',()=>{
 const smoke=readFileSync(new URL('./wgpu-grid-keyboard-smoke.ts',import.meta.url),'utf8'),impl=readFileSync(new URL('./wgpu-restock-acceptance.ts',import.meta.url),'utf8');
 expect(smoke.indexOf('for (const language of locales')).toBeLessThan(smoke.indexOf('receipt.restock = await restockAcceptance'));expect(smoke.indexOf('receipt.restock = await restockAcceptance')).toBeLessThan(smoke.indexOf('pass: true'));
 expect(impl).toContain('browser.newContext(');expect(impl).toContain('await context.close()');expect(impl).toContain("a.action==='stockFromCatalogue'");expect(impl).toContain("a.action==='setActiveExample'");
});
