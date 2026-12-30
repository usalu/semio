/** 🧪 Same-parse Boolean proof never discloses source tokens. */
import {expect,test} from 'bun:test';import './ifc-coordinate-boolean-preload.ts';import {resolve} from 'node:path';import {root} from './ifc-straight-sectioned-solid-fixture.ts';
const {evaluateOwnedCoordinateBoolean,parseIfc4x3Step}=await import(resolve(root,'🚪️io/step.ts'));
const source=await Bun.file(resolve(root,'🧪️fixtures/official-cert/Building-Structural.ifc')).text();
const changed=source.replaceAll('(960.355,0.,4336.091)','(960.35500000000001,0.,4336.091)');
test('same-binary64 authored source gives independent Boolean results',async()=>{expect(await parseIfc4x3Step(source)).toEqual(await parseIfc4x3Step(changed));expect(await evaluateOwnedCoordinateBoolean(source,85n,[121,118,122])).toBe(true);expect(await evaluateOwnedCoordinateBoolean(changed,85n,[121,118,122])).toBe(false);});
test('missing, bad ordinal and forked source never give a proof',async()=>{expect(await evaluateOwnedCoordinateBoolean(source,999n,[121,118,122])).toBeUndefined();expect(await evaluateOwnedCoordinateBoolean(source,85n,[121,118,999])).toBeUndefined();expect(await evaluateOwnedCoordinateBoolean(await parseIfc4x3Step(source),85n,[121,118,122])).toBeUndefined();});
test('cancellation before or during original parse cannot return proof',async()=>{const abort=new AbortController();await expect(evaluateOwnedCoordinateBoolean(source,85n,[121,118,122],{signal:abort.signal,progress(p:any){if(p.phase==='parse')abort.abort()}})).rejects.toBeDefined();});

test('all three axes participate and unavailable precision is refused',async()=>{const offPlane=source.replaceAll('(960.355,0.,4336.091)','(960.355,0.00000000000001,4336.091)');expect(await evaluateOwnedCoordinateBoolean(offPlane,85n,[121,118,122])).toBe(false);const long=source.replaceAll('(960.355,0.,4336.091)','(960.355'+('0'.repeat(65))+',0.,4336.091)');expect(await evaluateOwnedCoordinateBoolean(long,85n,[121,118,122])).toBeUndefined();});
