/** 🔬 Measures the virtual exact shared-vertex separation against real retained models. */
import {dirname} from 'node:path';import {plugin} from 'bun';import {file,candidate} from './ifc-terrain-separation-overlay.ts';plugin({name:'exact-shared-vertex',setup(b){b.onLoad({filter:/boolean\/🟦️[.]ts$/},()=>({contents:candidate.replace('&&exactSharedVertexSeparation(a.p,other)','&&((globalThis as any).__seamChecks=((globalThis as any).__seamChecks??0)+1,exactSharedVertexSeparation(a.p,other))'),loader:'ts',resolveDir:dirname(file)}));}});await import('./ifc-cert-geometry-census.ts');

console.log('EXACT-CHECKS',(globalThis as any).__seamChecks??0);
