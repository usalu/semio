import { readFile, mkdir, writeFile } from 'node:fs/promises';
const dir = import.meta.dir, fixture = JSON.parse(await readFile(dir+'/metal-bandsaw-crosscut.json','utf8'));
const n = v => Number.isInteger(v) ? v+'.0' : String(v);
const a = v => '['+v.map(x => Array.isArray(x) ? a(x) : n(x)).join(',')+']';
let tests = '';
for (const row of fixture.cases) {
  const stock={...fixture.stock,...row.stock}, machine={...fixture.machine,...row.machine};
  const delta=(row.cut?.x ?? fixture.cut.x)-fixture.cut.x;
  const shift = point => [point[0]+delta,point[1],point[2]];
  const cut={...fixture.cut,approach:shift(fixture.cut.approach),contact:shift(fixture.cut.contact),finish:shift(fixture.cut.finish),...row.cut};
  const cert=stock.material==='mildSteel' && stock.shape==='certifiedAlignedBox' && cut.clampSide==='minX';
  tests += `{ let p=plan_metal_bandsaw(${a([stock.min,stock.max])},${cert}, MetalBandsawSettings { kerf:${n(machine.kerf)},blade_width:${n(machine.bladeWidth)},throat_depth:${n(machine.throatDepth)},max_cut_height:${n(machine.maxCutHeight)},minimum_clamp_length:${n(machine.minimumClampLength)},minimum_offcut_length:${n(machine.minimumOffcutLength)},approach_clearance:${n(machine.approachClearance)} },MetalBandsawCut { station:${n(cut.x)},approach:${a(cut.approach)},contact:${a(cut.contact)},finish:${a(cut.finish)} },&${a(row.occupied??[])},1e-9); assert_eq!(p.is_some(),${row.admitted},"${row.id}");`;
  if(row.admitted) tests += `let p=p.unwrap(); let expected=${a(fixture.expected.pieces)}; for i in 0..2 { for j in 0..2 { for k in 0..3 { assert!((p.pieces[i][j][k]-expected[i][j][k]).abs()<1e-12); } } } assert!((p.removed_volume-${n(fixture.expected.removedVolume)}).abs()<1e-12); assert!((p.cutting_travel-${n(fixture.expected.cuttingTravel)}).abs()<1e-12); assert!((p.approach_travel-${n(fixture.expected.approachTravel)}).abs()<1e-12);`;
  tests += '}\n';
}
const source = await readFile(dir+'/metal-bandsaw-planner.rs','utf8');
const more = `#[test] fn clearance_and_invalid_numbers_fail_closed() { let s=MetalBandsawSettings {kerf:0.002,blade_width:0.013,throat_depth:0.1,max_cut_height:0.06,minimum_clamp_length:0.08,minimum_offcut_length:0.04,approach_clearance:0.01}; let c=MetalBandsawCut {station:0.25,approach:[0.25,0.04,0.06],contact:[0.25,0.04,0.05],finish:[0.25,0.04,0.0]}; let b=[[0.0,0.0,0.0],[0.4,0.08,0.05]]; assert!(plan_metal_bandsaw(b,true,s,c,&[[[0.249,0.02,0.055],[0.26,0.03,0.07]]],1e-9).is_none()); assert!(plan_metal_bandsaw(b,true,s,c,&[[[0.3,0.02,0.055],[0.31,0.03,0.07]]],1e-9).is_some()); assert!(plan_metal_bandsaw(b,true,s,c,&[[[f64::NAN,0.0,0.0],[1.0,1.0,1.0]]],1e-9).is_none()); assert!(plan_metal_bandsaw(b,true,s,MetalBandsawCut {station:f64::NAN,..c},&[],1e-9).is_none()); }`;
await mkdir(dir+'/🗑️generated',{recursive:true});
await writeFile(dir+'/🗑️generated/metal-bandsaw-native-test.rs',source+'\n#[test] fn neutral_fixture() {\n'+tests+'}\n'+more);
console.log('Generated Rust tests for '+fixture.cases.length+' neutral cases and clearance checks.');
