// Independent oracle for the cut/drill mutation snapshots; prints canonical Flow JSON and its SHA-256 child id.
import { readFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
function makeFlow(s, includeInput) {let nodes=s.stepPayloads.map((st,i)=>{let params=[{key:'enabled',value:String(st.enabled)}];if(st.origin)params.push({key:'originMachineId',value:st.origin.machineId},{key:'originCapabilityId',value:st.origin.capabilityId});if(includeInput)params.push({key:'input',value:st.input});let pose=st.measure.pose;if(pose){for(let [key,v] of [['posePositionX',pose.position[0]],['posePositionY',pose.position[1]],['posePositionZ',pose.position[2]],['poseAxisX',pose.axis[0]],['poseAxisY',pose.axis[1]],['poseAxisZ',pose.axis[2]],['poseAngle',pose.angle]])params.push({key,value:String(v)})}if(st.measure.measure==='drill')params.push({key:'radius',value:String(st.measure.radius)},{key:'depth',value:String(st.measure.depth)});else if(['cut','attach'].includes(st.measure.measure)){let child=s.toolSolids.find(c=>c.childId.startsWith('tool-'+st.id+'-'));if(child)params.push({key:'toolChildId',value:child.childId})}else throw Error('unsupported '+st.measure.measure);return {id:st.id,kind:st.measure.measure,label:st.label,params,position:{x:i*200,y:0}}});let edges=s.stepPayloads.slice(1).map((st,i)=>({id:`e-${s.stepPayloads[i].id}-${st.id}`,from:{node:s.stepPayloads[i].id,port:'out'},to:{node:st.id,port:'in'},kind:'sequence'}));return JSON.stringify({schema:'stdio.semio.flow',nodes,edges}).replace(/"position":\{"x":(\d+),"y":0\}/g,'"position":{"x":$1.0,"y":0.0}')}
const snapshot = JSON.parse(await readFile(process.argv[2], 'utf8'));
let serialized = makeFlow(snapshot, true);
const edges = snapshot.stepPayloads.filter(step => /#\d+$/.test(step.input)).map(step => {
  const match = /^(.*)#(\d+)$/.exec(step.input);
  return { id: `e-${step.input}-${step.id}`, from: { node: match[1], port: `out#${match[2]}` }, to: { node: step.id, port: 'in' }, kind: 'piece' };
});
serialized = serialized.replace(/,"edges":\[.*\]\}$/, ',"edges":' + JSON.stringify(edges) + '}');
console.log(serialized);
console.log('steps-flow-' + createHash('sha256').update(serialized).digest('hex').slice(0, 16));
