"""🏠️ Builds `stop-needs-a-home-stage`: `stopServiceJobsV1` no longer falls back to the real home folder; a caller that names none gets an error and nothing is unloaded or removed. Usage: python3 -I stop-needs-home-stage.py"""
import hashlib,json,os,re,shutil
R='/Users/ueli/Documents/semio/';S='/Users/ueli/.local/share/semio/stop-needs-a-home-stage/';P='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/';L=P+'🏗️composition/🌐️host/🍎️launchd/'
shutil.rmtree('/Users/ueli/.local/share/semio/stop-needs-a-home-stage',ignore_errors=True);os.makedirs(S+'base');bases={}
def edit(p,*pairs):
    b=open(R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-40:],t.count(a),a[:80]);t=t.replace(a,c)
    os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
edit(L+'🟨️.mjs',
 ('a job that is not loaded is no failure. Answers how many jobs were unloaded. */','a job that is not loaded is no failure. Answers how many jobs were unloaded. `home` has no default: a caller that forgets it gets an error instead of removing the property lists of the real services. */'),
 ('export function stopServiceJobsV1({platform=process.platform,uid=process.getuid?.(),home=homedir(),run,','export function stopServiceJobsV1({platform=process.platform,uid=process.getuid?.(),home,run,'),
 (' if(platform!=="darwin"||uid===undefined)return 0;\n recordStopRequestV1(',' if(platform!=="darwin"||uid===undefined)return 0;\n if(!home)throw Error("The home folder whose service jobs are stopped must be named / Der Home-Ordner, dessen Dienst-Jobs beendet werden, muss genannt sein");\n recordStopRequestV1('))
d=open(R+L+'🟨️.d.mts',encoding='utf8').read();m=re.search(r'export function stopServiceJobsV1\([^\n]*',d)[0];assert m.count('home?:string')==1,m
edit(L+'🟨️.d.mts',(m,m.replace('home?:string','home:string|undefined')))
edit(P+'🧪️tests/🍎️launchd/🟦️.ts',('  expect(stopServiceJobsV1({platform:"linux",uid:501,home,run:()=>{throw Error("never");}})).toBe(0);\n','  expect(stopServiceJobsV1({platform:"linux",uid:501,home,run:()=>{throw Error("never");}})).toBe(0);\n  const untouched=launchd({jobs:[{label:label("a"),runs:1}]}),lost:string[]=[];\n  for(const missing of [undefined,""])expect(()=>stopServiceJobsV1({platform:"darwin",uid:501,home:missing,run:untouched.run,files:()=>[label("a")+".plist"],remove:path=>{lost.push(path);}})).toThrow("Home-Ordner");\n  expect([untouched.jobs.size,untouched.calls,lost]).toEqual([1,[],[]]);\n'))
json.dump({"version":1,"id":"stop-needs-a-home-stage","lane":"agent","title":"Stopping the service jobs needs a named home folder, never the real one by default","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
