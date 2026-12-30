'use strict';

const MAX_BREP_TOPOLOGY_BYTES = 262144;
const MAX_ITEMS = 4096;

/** 📦️ Validates the finite shape and graph of an already byte-admitted exchange value. */
function readTopology(m) {
  const fail = code => { throw new Error(code); };
  const check = (condition, code) => { if (!condition) fail(code); };
  const object = (v, keys) => {
    check(v !== null && typeof v === 'object' && !Array.isArray(v), 'shape');
    check(Object.keys(v).length === keys.length && keys.every(k => Object.hasOwn(v, k)), 'shape');
  };
  const array = (v, min = 0) => { check(Array.isArray(v) && v.length >= min && v.length <= MAX_ITEMS, 'size'); };
  const number = v => check(typeof v === 'number' && Number.isFinite(v), 'number');
  const vector = (v, n) => { array(v, n); check(v.length === n, 'shape'); v.forEach(number); };
  const ref = (i, a) => check(Number.isSafeInteger(i) && i >= 0 && i < a.length, 'reference');
  const range = v => { vector(v, 2); check(v[0] !== v[1], 'range'); };
  const tolerance = v => { number(v); check(v >= 0, 'tolerance'); };
  const labels = new Set();
  const label = v => {
    check(typeof v === 'string' && /^(0|[1-9][0-9]*)$/.test(v) && v.length <= 20, 'label');
    check(BigInt(v) <= 18446744073709551615n && !labels.has(v), 'label'); labels.add(v);
  };
  const dot = (a, b) => a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
  const frame = v => {
    object(v, ['origin','x','y','z']);
    for (const k of ['origin','x','y','z']) vector(v[k], 3);
    const { x, y, z } = v;
    const normal = [x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]];
    check([dot(x,x)-1,dot(y,y)-1,dot(z,z)-1,dot(x,y),dot(x,z),dot(y,z),dot(normal,z)-1].every(error => Math.abs(error) <= 1e-10), 'frame');
  };
  const geometry = (v, dimension, surface = false) => {
    check(v && typeof v === 'object', 'shape');
    const fields = surface ? {
      plane: ['frame'], cylinder: ['frame','radius'], cone: ['frame','halfAngle'], sphere: ['frame','radius'], torus: ['frame','majorRadius','minorRadius']
    } : dimension === 3 ? {
      line: ['origin','direction'], circle: ['frame','radius'], ellipse: ['frame','majorRadius','minorRadius']
    } : { line: ['origin','direction'], circle: ['center','radius'], ellipse: ['center','xAxis','majorRadius','minorRadius'] };
    check(Object.hasOwn(fields, v.kind), 'geometry');
    object(v, ['kind', ...fields[v.kind]]);
    for (const k of fields[v.kind]) {
      if (k === 'frame') frame(v[k]);
      else if (['origin','direction','center','xAxis'].includes(k)) vector(v[k], dimension);
      else { number(v[k]); check(v[k] > 0, 'geometry'); }
    }
    if (v.kind === 'cone') check(v.halfAngle < Math.PI / 2, 'geometry');
    if (v.kind === 'torus') check(v.majorRadius > v.minorRadius, 'geometry');
  };
  const pools = ['vertices','curves3','curves2','surfaces','edges','loops','faces','shells','solids'];
  object(m, ['format','version',...pools]);
  check(m.format === 'SEMIO_brep' && m.version === 2, 'version');
  for (const k of pools) array(m[k], 1);
  for (const v of m.vertices) { object(v, ['position','tolerance','label']); vector(v.position,3); tolerance(v.tolerance); label(v.label); }
  m.curves3.forEach(v => geometry(v,3)); m.curves2.forEach(v => geometry(v,2)); m.surfaces.forEach(v => geometry(v,3,true));
  for (const e of m.edges) { object(e,e.kind === 'collapsed' ? ['kind','curve','range','start','end','tolerance','label'] : ['curve','range','start','end','tolerance','label']); ref(e.curve,m.curves3); range(e.range); ref(e.start,m.vertices); ref(e.end,m.vertices); tolerance(e.tolerance); label(e.label); const g=m.curves3[e.curve]; if (e.kind === 'collapsed') check(e.start === e.end && g.kind === 'line' && g.direction.every(x=>x === 0), 'collapsed'); else if (g.kind === 'line') check(g.direction.some(x=>x !== 0), 'geometry'); }
  let count = 0;
  for (const l of m.loops) {
    object(l,['coedges']); array(l.coedges,1); count += l.coedges.length; check(count <= MAX_ITEMS, 'size');
    for (const c of l.coedges) { object(c,['edge','forward','pcurve','range']); ref(c.edge,m.edges); check(typeof c.forward === 'boolean','shape'); ref(c.pcurve,m.curves2); range(c.range); }
    for (let i=0;i<l.coedges.length;i++) {
      const a=l.coedges[i], b=l.coedges[(i+1)%l.coedges.length], ea=m.edges[a.edge], eb=m.edges[b.edge];
      check((a.forward ? ea.end : ea.start) === (b.forward ? eb.start : eb.end), 'loop');
    }
  }
  for (const f of m.faces) { object(f,['surface','outer','inners','flipped','tolerance','label']); ref(f.surface,m.surfaces); ref(f.outer,m.loops); array(f.inners); f.inners.forEach(i=>ref(i,m.loops)); check(typeof f.flipped === 'boolean','shape'); tolerance(f.tolerance); label(f.label); }
  for (const s of m.shells) { object(s,['faces','label']); array(s.faces,1); s.faces.forEach(i=>ref(i,m.faces)); label(s.label); }
  for (const s of m.solids) { object(s,['outer','inners','label']); ref(s.outer,m.shells); array(s.inners); s.inners.forEach(i=>ref(i,m.shells)); label(s.label); }
  const own = (owners, i) => { check(!owners.has(i), 'ownership'); owners.add(i); };
  const shells = new Set(), faces = new Set(), loops = new Set(), edges = new Set(), vertices = new Set(), curves3 = new Set(), curves2 = new Set(), surfaces = new Set();
  const edgeShell = new Map(), vertexShell = new Map();
  const bind = (map, id, shell) => { if (map.has(id)) check(map.get(id) === shell, 'ownership'); else map.set(id,shell); };
  for (const solid of m.solids) for (const si of [solid.outer,...solid.inners]) {
    own(shells,si);
    const shell=m.shells[si], uses=new Map(), adjacent=new Map(shell.faces.map(i=>[i,new Set()]));
    for (const fi of shell.faces) {
      own(faces,fi); const face=m.faces[fi]; surfaces.add(face.surface);
      for (const li of [face.outer,...face.inners]) {
        own(loops,li);
        for (const c of m.loops[li].coedges) {
          edges.add(c.edge); curves2.add(c.pcurve); const e=m.edges[c.edge];
          bind(edgeShell,c.edge,si); bind(vertexShell,e.start,si); bind(vertexShell,e.end,si);
          vertices.add(e.start); vertices.add(e.end); curves3.add(e.curve);
          if (!uses.has(c.edge)) uses.set(c.edge,[]);
          uses.get(c.edge).push({face:fi,forward:c.forward,loop:li,coedge:c});
        }
      }
    }
    for (const [edgeId,pair] of uses) {
      if (m.edges[edgeId].kind === 'collapsed') {
        check(pair.length === 1, 'manifold');
        const use=pair[0], face=m.faces[use.face], surface=m.surfaces[face.surface], loop=m.loops[use.loop].coedges;
        check(surface.kind === 'sphere' && use.loop === face.outer && face.inners.length === 0 && loop.length === 4, 'collapsed');
        const near=(a,b)=>Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) <= 1e-10;
        const vec=(a,b)=>a.length === b.length && a.every((v,i)=>near(v,b[i]));
        const at=loop.indexOf(use.coedge), seq=Array.from({length:4},(_,i)=>loop[(at+i)%4]);
        const opposite=m.edges[seq[2].edge];
        const sign=seq[0].forward ? -1 : 1, h=Math.PI/2, turn=2*Math.PI;
        const line=(c,o,d)=>c.kind === 'line' && vec(c.origin,o) && vec(c.direction,d);
        check(opposite.kind === 'collapsed' && seq[2].forward !== seq[0].forward && seq[1].edge === seq[3].edge && seq[1].forward !== seq[3].forward, 'collapsed');
        const ordered=sign === -1 ? seq : [seq[2],seq[3],seq[0],seq[1]];
        const south=m.edges[ordered[0].edge], north=m.edges[ordered[2].edge], seam=m.edges[ordered[1].edge], sg=m.curves3[seam.curve], frame=surface.frame;
        const polePoint=k=>frame.origin.map((v,i)=>v+k*surface.radius*frame.z[i]);
        const trim=(c,o,d,r)=>line(m.curves2[c.pcurve],o,d) && vec(c.range,r);
        check(ordered[0].forward && ordered[1].forward && !ordered[2].forward && !ordered[3].forward && seam.start === south.start && seam.end === north.start && south.start !== north.start, 'collapsed');
        check(vec(m.vertices[south.start].position,polePoint(-1)) && vec(m.vertices[north.start].position,polePoint(1)) && vec(m.curves3[south.curve].origin,polePoint(-1)) && vec(m.curves3[north.curve].origin,polePoint(1)), 'collapsed');
        check(vec(south.range,[0,turn]) && vec(north.range,[0,turn]) && vec(seam.range,[-h,h]), 'collapsed');
        check(sg.kind === 'circle' && near(sg.radius,surface.radius) && vec(sg.frame.origin,frame.origin) && vec(sg.frame.x,frame.x) && vec(sg.frame.y,frame.z) && vec(sg.frame.z,frame.y.map(v=>-v)), 'collapsed');
        check(trim(ordered[0],[0,-h],[1,0],[0,turn]) && trim(ordered[1],[turn,0],[0,1],[-h,h]) && trim(ordered[2],[0,h],[1,0],[0,turn]) && trim(ordered[3],[0,0],[0,1],[-h,h]), 'collapsed');
        check(m.edges.every((e,i)=>![south.start,north.start].some(v=>e.start === v || e.end === v) || [ordered[0].edge,ordered[1].edge,ordered[2].edge].includes(i)), 'collapsed');
        continue;
      }
      check(pair.length === 2 && pair[0].forward !== pair[1].forward, 'manifold');
      adjacent.get(pair[0].face).add(pair[1].face); adjacent.get(pair[1].face).add(pair[0].face);
    }
    const visited=new Set(), pending=[shell.faces[0]];
    while (pending.length) { const i=pending.pop(); if (visited.has(i)) continue; visited.add(i); for (const j of adjacent.get(i)) if (!visited.has(j)) pending.push(j); }
    check(visited.size === shell.faces.length, 'shell');
  }
  for (const [seen,k] of [[shells,'shells'],[faces,'faces'],[loops,'loops'],[edges,'edges'],[vertices,'vertices'],[curves3,'curves3'],[curves2,'curves2'],[surfaces,'surfaces']]) check(seen.size === m[k].length, 'unreachable');
  return m;
}

/** 🎟️ Admits bounded topology text for independent contract checks. */
function admitTopology(text) {
  if (typeof text !== 'string' || text.length > MAX_BREP_TOPOLOGY_BYTES || new TextEncoder().encode(text).length > MAX_BREP_TOPOLOGY_BYTES) throw new Error('size');
  let value;
  try { value = JSON.parse(text); } catch { throw new Error('json'); }
  readTopology(value);
  return { topologyAdmitted:true, geometryCertified:false };
}

module.exports = { MAX_BREP_TOPOLOGY_BYTES, admitTopology, readTopology };
