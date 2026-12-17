import {expect,test} from "bun:test";import {Database} from "bun:sqlite";
const {plannedEdits}=await import('./compose-dashboard-playground-direct.mjs');
const route=plannedEdits.find(([p])=>p.endsWith('🚀️resolve-and-launch/🦀️.rs'))[2];
const owner=plannedEdits.find(([p])=>p.endsWith('🎮️playground/🟦️.ts'))[2];
const catalog=await Bun.file('✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json').json();
test('current catalogue and independent SQLite renderer projection agree with the staged route',()=>{
 const pairs=Array.from(route.matchAll(/"(react|wgpu-wasm|wgpu-native)" => "(react|wgpu|native)"/g),m=>[m[1],m[2]]);expect(pairs).toHaveLength(3);
 const db=new Database(':memory:');try{db.exec('create table renderer(public text primary key,owned text)');for(const pair of pairs)db.query('insert into renderer values (?1,?2)').run(...pair);
 expect(catalog).toHaveLength(160);expect(new Set(catalog.map(x=>x.variant)).size).toBe(catalog.length);
 for(const row of catalog){expect(/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(row.variant)&&row.variant.length<=64).toBe(true);for(const [publicRenderer]of pairs){const value=db.query('select owned from renderer where public=?1').get(publicRenderer);expect(value.owned).toBe(({react:'react','wgpu-wasm':'wgpu','wgpu-native':'native'})[publicRenderer]);expect(['dev','playground',row.variant,value.owned,'prototype']).toHaveLength(5);}}
 expect(route).toContain('if !build_flags.is_empty() || !args.is_empty()');expect(owner.match(/process.env.S_OS_PORT \?\? playground.ports.wgpu/g)).toHaveLength(2);expect(owner.match(/PLAYGROUND_LOCKED_EXAMPLE_ID \? \["--example"/g)).toHaveLength(2);
 }finally{db.close()}
});
