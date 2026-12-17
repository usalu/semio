import { resolve, sep } from "node:path";
const root=resolve(process.cwd()) + sep;
const policy="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs";
const ladder="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs";
const cases="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json";
const files=[
[policy,'    pub fn clear(&mut self){self.wait.clear()}','    pub fn clear(&mut self){self.wait.clear()}\n    /// ✅️ Proven archive dependency progress restarts both independent witnesses.\n    pub fn progress(&mut self){self.clear();self.clear_poll()}'],
[policy,'if turn["progress"].as_bool().unwrap_or(false){tracker.clear();continue}','if turn["progress"].as_bool().unwrap_or(false){tracker.progress();continue}',2],
[ladder,'archive_wait_effect(matches!(unit,MaintenanceUnit::Stage(8|14|15|24)|MaintenanceUnit::Pressure(8|14|24)),archive_waited){ArchiveWaitEffect::Clear=>self.maintenance.archive_stall.clear()',
'archive_wait_effect(matches!(unit,MaintenanceUnit::Stage(8|14|24)|MaintenanceUnit::Pressure(8|14|24))||matches!(unit,MaintenanceUnit::Stage(15))&&self.ingest.document_blocks_pending_effects(),archive_waited){ArchiveWaitEffect::Clear=>self.maintenance.archive_stall.progress()'],
[cases,'"id": "a-faulted-load-that-still-retires-is-never-stalled-again",','"id": "a-faulted-load-that-still-retires-is-never-stalled-again",']
];
const staged=new Map();
for(const [path,before,after,expected=1] of files){let text=staged.get(path)??await Bun.file(root+path).text();let n=text.split(before).length-1;if(n!==expected)throw Error(`Expected ${expected} anchors in ${path}; found ${n}`);staged.set(path,text.replaceAll(before,after));}
const corpus=JSON.parse(staged.get(cases));
if(corpus.holds.some(x=>x.id==="dependency-progress-restarts-unchanged-poll-witness"))throw Error("case exists");
corpus.holds.push({id:"dependency-progress-restarts-unchanged-poll-witness",turns:[{pollCompleted:131,nowUs:1000,repeat:64},{progress:true},{pollCompleted:131,nowUs:2000,repeat:64},{progress:true},{pollCompleted:131,nowUs:3000,repeat:64}]});
corpus.scenarios.push({id:"unchanged-polls-expire-after-final-dependency-progress",expectAxis:null,expectBy:"polls",expectObservation:129,slackUs:1,turns:[{pollCompleted:131,nowUs:1000,repeat:64},{progress:true},{pollCompleted:131,nowUs:2000,repeat:65}]});
staged.set(cases,JSON.stringify(corpus,null,1)+"\n");
if(process.argv.includes("--apply"))for(const[path,text]of staged)await Bun.write(root+path,text);
console.log(`Validated ${files.length} anchors across ${staged.size} files${process.argv.includes("--apply")?"; applied":"; no files changed"}`);
export {staged,root};
