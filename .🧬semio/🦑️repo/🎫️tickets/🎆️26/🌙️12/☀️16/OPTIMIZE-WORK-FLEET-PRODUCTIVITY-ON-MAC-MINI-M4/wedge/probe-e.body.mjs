const d=readdirSync(join(entry,"code")).filter(n=>n.startsWith("c3127b"))[0];
const boot=join(entry,"code",d,"files",manifest.module,"🔁️replica","🥾️entry","🟨️.mjs");
const r=spawnSync(process.execPath,[boot,"install","--worktree",wt,"--store",manifest.store??"/x"],{encoding:"utf8",timeout:60000,env:{...process.env,SEMIO_FLEET_ENTRY_DIR:entry}});
return {st:r.status,sig:r.signal,out:(r.stdout||"").slice(-100),err:(r.stderr||"").replace(/\u{1F300}-\u{1FAFF}/gu,"").trim().split("\n").slice(0,4).join("|").slice(0,200)};
