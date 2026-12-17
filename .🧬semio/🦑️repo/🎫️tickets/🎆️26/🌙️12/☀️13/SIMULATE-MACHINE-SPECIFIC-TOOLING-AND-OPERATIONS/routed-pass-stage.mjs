import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { createTwoFilesPatch } from 'diff';
import { createHash } from 'node:crypto';
import { dirname } from 'node:path';
const ticket = decodeURIComponent(new URL('.', import.meta.url).pathname);
const root = '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';
const files = new Map();
function get(path) { if (!files.has(path)) { const original = existsSync(path) ? readFileSync(path, 'utf8') : ''; files.set(path, { original, value: original }); } return files.get(path); }
function change(path, old, replacement) { const file=get(path); const at=file.value.indexOf(old); if(at<0) throw Error('missing anchor in '+path+': '+old.slice(0,120)); file.value=file.value.slice(0,at)+replacement+file.value.slice(at+old.length); }
const schema=root+'🧬️schema/📸️snapshot/📐️document-records/🦀️.rs';
change(schema,'    WetCure { duration_seconds: f64, blanket_width: f64, blanket_depth: f64, pose: Pose },', '    WetCure { duration_seconds: f64, blanket_width: f64, blanket_depth: f64, pose: Pose },\n    /// 🛤️ A vertical flat-end cutter following two authored planar endpoints on the stock top.\n    RoutedPass {\n        #[dsl(unit = "m")]\n        diameter: f64,\n        #[dsl(unit = "m")]\n        depth: f64,\n        path: [[f64; 2]; 2],\n        pose: Pose,\n    },');
change(schema,'            ProcessMeasure::Cut { .. } => "cut",','            ProcessMeasure::RoutedPass { .. } => "routedPass",\n            ProcessMeasure::Cut { .. } => "cut",');
change(schema,'            ProcessMeasure::Cut { pose, .. } |','            ProcessMeasure::RoutedPass { pose, .. } | ProcessMeasure::Cut { pose, .. } |');
const names=['geometry','validation','resolve','recipe','flow','sqlite','sqlite-semantic','owned','command','action','interaction','preview-kernel','replay','replay-guard','tests','archive-tests','demo','interaction-tests','update','ui'];
const failures=[];
const semantic=root+'🚪️io/🪶️sqlite/📸️snapshot/🧮️semantic/🦀️.rs';
change(semantic,'MeasureRecipe::PocketCut{diameter,depth}=>s.texts([diameter.as_str(),depth.as_str()])?,','MeasureRecipe::PocketCut{diameter,depth}|MeasureRecipe::RoutedPass{diameter,depth}=>s.texts([diameter.as_str(),depth.as_str()])?,');
change(semantic,'ProcessMeasure::Drill{radius,depth,..}=>{s.add(16)?;s.float(*radius)?;s.float(*depth)?;}','ProcessMeasure::Drill{radius,depth,..}=>{s.add(16)?;s.float(*radius)?;s.float(*depth)?;},ProcessMeasure::RoutedPass{diameter,depth,path,..}=>{s.add(16)?;s.float(*diameter)?;s.float(*depth)?;for point in path{s.add(24)?;s.float(point[0])?;s.float(point[1])?;}}');
change(semantic,'"pocket-cut"=>("pocketCut",2),','"pocket-cut"=>("pocketCut",2),"routed-pass"=>("routedPass",2),');
change(semantic,'"drill"=>{pose(&mut s,record(field(m,2)?)?)?;s.add(16)?;float(&mut s,field(m,0)?)?;float(&mut s,field(m,1)?)?;},','"drill"=>{pose(&mut s,record(field(m,2)?)?)?;s.add(16)?;float(&mut s,field(m,0)?)?;float(&mut s,field(m,1)?)?;},"routed-pass"=>{pose(&mut s,record(field(m,3)?)?)?;s.add(16)?;float(&mut s,field(m,0)?)?;float(&mut s,field(m,1)?)?;let F::Tuple(points)=field(m,2)? else{return Err(invalid())};if points.len()!=2{return Err(invalid())}for point in points{let F::Tuple(point)=point else{return Err(invalid())};if point.len()!=2{return Err(invalid())}s.add(24)?;float(&mut s,&point[0])?;float(&mut s,&point[1])?;}},');
for (const name of names) {
 const text=readFileSync(ticket+'routed-pass-'+name+'.patch','utf8'); let path=''; let lines=text.split('\n');
 for(let i=0;i<lines.length;i++) { if(lines[i].startsWith('+++ b/')){path=lines[i].slice(6).trimEnd();continue;} if(!lines[i].startsWith('@@ '))continue; let old=[],fresh=[]; for(i++;i<lines.length&&!lines[i].startsWith('@@ ')&&!lines[i].startsWith('diff --git ');i++){let line=lines[i];if(line.startsWith('-'))old.push(line.slice(1));else if(line.startsWith('+'))fresh.push(line.slice(1));else if(line.startsWith(' ')){old.push(line.slice(1));fresh.push(line.slice(1));}} i--;
  const before=old.join('\n'),after=fresh.join('\n'),file=get(path);
  if(name==='sqlite-semantic')continue;
  if(name==='recipe' && before.trim()==='PocketCut { diameter: String, depth: String },') {change(path,'    WetCure { duration: String, width: String, depth: String },','    WetCure { duration: String, width: String, depth: String },\n    /// 🛤️ A vertical end mill following an explicitly authored planar route.\n    RoutedPass { diameter: String, depth: String },');continue;}
  if(name==='sqlite' && before.includes('const TABLES:')) {change(path,'const TABLES: [(&str, usize); 39]','const TABLES: [(&str, usize); 42]');continue;}
  if(name==='sqlite' && path.endsWith('.rs') && before.includes('process3_rule_operand_constant')) {const extra=after.slice(before.length);change(path,'    ("process3_recipe_wet_cure", 5),','    ("process3_recipe_wet_cure", 5),'+extra);continue;}
  if(name==='sqlite' && before.includes('if !matches!(&step.measure')) {change(path,'        if matches!(&step.measure, ProcessMeasure::Cut { .. } | ProcessMeasure::Attach { .. }) {\n            add(2)?;\n        }','        if matches!(&step.measure, ProcessMeasure::Cut { .. } | ProcessMeasure::Attach { .. }) { add(2)?; }\n        if let ProcessMeasure::RoutedPass { path, .. } = &step.measure { add(path.len())?; }');continue;}
  if(name==='flow' && before.includes('ProcessMeasure::Drill { .. } => None')) {change(path,'ProcessMeasure::Drill { .. } | ProcessMeasure::WetCure { .. } => None','ProcessMeasure::Drill { .. } | ProcessMeasure::WetCure { .. } | ProcessMeasure::RoutedPass { .. } => None');continue;}
  if(name==='flow' && (before.includes('pub fn process_step_from_flow_node(') || before.includes('pub fn process_steps_from_flow_snapshot(') || before.includes('ProcessStep { id: node.id.clone()') || before.includes('let back = process_step_from_flow_node') || before.includes('let recovered = process_steps_from_flow_snapshot')))continue;
  if(name==='recipe' && before.includes('ProcessMeasure::Cut { pose, .. } |')) {change(path,'            ProcessMeasure::Cut { pose, .. } |','            ProcessMeasure::RoutedPass { pose, .. } | ProcessMeasure::Cut { pose, .. } |');continue;}
  if(name==='owned' && before.includes('ProcessMeasure::Drill')) {change(path,'ProcessMeasure::Drill { .. } | ProcessMeasure::WetCure { .. } => Ok(0)','ProcessMeasure::Drill { .. } | ProcessMeasure::WetCure { .. } | ProcessMeasure::RoutedPass { .. } => Ok(0)');continue;}
  if(name==='interaction' && before.includes('ProcessMeasure::Drill { radius, depth, pose }')) {change(path,'        ProcessMeasure::Drill { radius, depth, pose } => (ghost_segments(&WorkingSolid::Cylinder { radius, height: depth }), pose),','        ProcessMeasure::Drill { radius, depth, pose } => (ghost_segments(&WorkingSolid::Cylinder { radius, height: depth }), pose),\n        ProcessMeasure::RoutedPass { .. } => return None,');continue;}
  if(name==='replay' && before.includes('ProcessMeasure::Cut { pose, .. } |')) {change(path,'            ProcessMeasure::Cut { pose, .. } |','            ProcessMeasure::RoutedPass { pose, .. } | ProcessMeasure::Cut { pose, .. } |');continue;}
  if(!before && !file.original){file.value=after+'\n';continue;} let at=file.value.indexOf(before); if(at>=0){file.value=file.value.slice(0,at)+after+file.value.slice(at+before.length);continue;}
  failures.push({name,path,before:before.slice(0,220),after:after.slice(0,220)});
 }
}
if(failures.length){console.log(JSON.stringify(failures,null,2));process.exitCode=1;}
else {
 const flow=get(root+'🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs');
 flow.value=flow.value.replaceAll('return Err("invalid routed parameters");','return Err("invalid routed parameters".into());').replaceAll('return Err("invalid routed pass");','return Err("invalid routed pass".into());');
 let patch='';for(const [path,file] of files){if(file.original!==file.value)patch+=createTwoFilesPatch(file.original?'a/'+path:'/dev/null','b/'+path,file.original,file.value,'','',{context:3});}const hash=value=>createHash('sha256').update(value).digest('hex');
 const changes=[...files].filter(([,file])=>file.original!==file.value);
 const sources=changes.map(([path,file])=>({path,exists:existsSync(path),sha256:existsSync(path)?hash(file.original):null}));
 const anchors={patchSha256:hash(patch),sources};
 if(process.argv.includes('--apply')) {
   const pinned=JSON.parse(readFileSync(ticket+'routed-pass-combined-anchors.json','utf8'));
   if(JSON.stringify(pinned)!==JSON.stringify(anchors) || hash(readFileSync(ticket+'routed-pass-combined.patch'))!==anchors.patchSha256) throw Error('candidate or source anchors changed; regenerate and review');
   const verify=source=>{const exists=existsSync(source.path);if(exists!==source.exists || (exists && hash(readFileSync(source.path))!==source.sha256))throw Error('source changed: '+source.path);if(!existsSync(dirname(source.path)))throw Error('parent directory missing: '+source.path);};
   for(const source of sources)verify(source);
   for(let i=0;i<changes.length;i++){verify(sources[i]);writeFileSync(changes[i][0],changes[i][1].value);}
   console.log('Applied '+changes.length+' preflighted files');
 } else {
   writeFileSync(ticket+'routed-pass-combined.patch',patch);
   writeFileSync(ticket+'routed-pass-combined-anchors.json',JSON.stringify(anchors,null,2)+'\n');
   console.log('Staged anchored patch for '+sources.length+' files');
 }}
