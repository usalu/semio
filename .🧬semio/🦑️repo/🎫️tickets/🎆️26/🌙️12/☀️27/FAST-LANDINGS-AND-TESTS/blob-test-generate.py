"""Builds `blob-test-stage` from live: the fleet test file with every test in it, made independent of the clock, plus its preload. Run: python3 -I blob-test-generate.py"""
import hashlib, json, os, re, shutil

LIVE = "/Users/ueli/Documents/semio"
STAGE = os.path.expanduser("~/.local/share/semio/blob-test-stage")
LIBRARY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
FOLDER = LIBRARY + "/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests"
TEST, PATIENT = FOLDER + "/🟦️.ts", FOLDER + "/🕰️patient/🟦️.ts"
LEDGER = "🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/🔣️.json"
bases = {}
shutil.rmtree(STAGE + "/tree", ignore_errors=True)
shutil.rmtree(STAGE + "/base", ignore_errors=True)


def read(path):
    data = open(os.path.join(LIVE, path), "rb").read()
    digest = hashlib.sha256(data).hexdigest()
    os.makedirs(STAGE + "/base", exist_ok=True)
    open(STAGE + "/base/" + digest, "wb").write(data)
    bases[path] = digest
    return data.decode()


def write(path, text):
    bases.setdefault(path, None)
    target = os.path.join(STAGE, "tree", path)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "w", encoding="utf8").write(text)


def swap(text, old, new, count=1):
    found = text.count(old)
    if found != count:
        raise SystemExit(f"expected {count} of {old!r}, found {found}")
    return text.replace(old, new)


write(PATIENT, """import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

/** 🕰️ A preload of the wrapper processes of a test session: no fleet call gives up on a busy machine before the suite's hang guard does, so what the cache holds decides hit and miss, never the clock. Without the named guard the policy stands.
 * @see ../../🧬️schema/🔣️.json */
const guard=Number(process.env.SEMIO_TEST_FLEET_DEADLINE_MILLISECONDS);
if(guard>0){
 const {timeouts,claim}=schema.definitions.Policy.const;
 Object.assign(timeouts,{lookupMilliseconds:guard,claimMilliseconds:guard,headMilliseconds:guard,blobMilliseconds:guard,rideThroughMilliseconds:guard});
 claim.minimumWaitMilliseconds=guard;
}
""")

s = read(TEST)
s = swap(s, 'import {join,resolve} from "node:path";', 'import {basename,join,resolve} from "node:path";')
s = swap(s, 'import unitSchema from "../../🧬️schema/🔣️.json" with {type:"json"};', 'import unitSchema from "../../🧬️schema/🔣️.json" with {type:"json"};\nimport suites from "../../../../🗂️suites/🔣️.json" with {type:"json"};')
s = swap(s, 'process.env.SEMIO_UNIT_CACHE_UPLOADER_IDLE_MS="1500";', '''process.env.SEMIO_UNIT_CACHE_UPLOADER_IDLE_MS="1500";
process.env.SEMIO_OFFLOAD="never";
process.env.SEMIO_REPO_SELF_REINSTALL="off";
for(const name of Object.keys(process.env))if(name.startsWith("SEMIO_REMOTE_CACHE_")||name.startsWith("SEMIO_FLEET_"))delete process.env[name];''')
s = swap(s, "afterAll(async()=>{", '''const hang=stretchedBudgetMillisecondsV1(suites.suites.find(suite=>suite.id==="cargo-unit-cache-processes")!.budgetMs);
const own=directory("own");
process.env.SEMIO_CAS_ROOT=join(own,"cas");process.env.SEMIO_HOST_CAPACITY_DIRECTORY=join(own,"capacity");process.env.SEMIO_MACHINE_STATE_DIRECTORY=realpathSync(base);
afterAll(async()=>{''')
s = swap(s, "type Session=Readonly<{code:number;output:string;milliseconds:number}>;", '''const patient=(guard:number)=>({BUN_OPTIONS:[process.env.BUN_OPTIONS,"--preload "+resolve(here,"🕰️patient/🟦️.ts")].filter(Boolean).join(" "),SEMIO_TEST_FLEET_DEADLINE_MILLISECONDS:String(guard)});
type Session=Readonly<{code:number;output:string;milliseconds:number}>;''')
s = swap(s, 'RUSTUP_TOOLCHAIN:"nightly-2026-07-20",...environment};', 'RUSTUP_TOOLCHAIN:"nightly-2026-07-20",...patient(hang),...environment};')
s = swap(s, "const count=(rows:readonly {kind:string}[],kind:string)=>rows.filter(row=>row.kind===kind).length;", '''const count=(rows:readonly {kind:string}[],kind:string)=>rows.filter(row=>row.kind===kind).length;
const slowed=(...machines:Machine[])=>machines.flatMap(m=>events(m).filter(row=>row.kind==="remote-skip"&&(row.reason??"").includes("[fleet-fault]")));''')
s = swap(s, "stretchedBudgetMillisecondsV1(60000)", "hang", 2)
s = swap(s, 'test("an encoded action result is read back,', '''test("the preload of a session raises the fleet deadlines of its processes to the named guard and changes nothing else, as an independent Python reading of the policy says",()=>{
 const program=join(directory("patient"),"policy.ts"),declared=resolve(here,"../🧬️schema/🔣️.json"),guard=777_777;
 writeFileSync(program,`console.log(JSON.stringify((await import(${JSON.stringify(resolve(here,"../🪪️identity/🟦️.ts"))})).FLEET_POLICY_V1));`);
 const read=(extra:Record<string,string|undefined>)=>{const child=spawnSync(process.execPath,[program],{encoding:"utf8",env:{...process.env,...extra},timeout:hang});expect(child.status,child.stderr).toBe(0);return JSON.parse(child.stdout);};
 const independent=spawnSync(testPythonV1()??"python3",["-I","-c","import json,sys\\np=json.load(open(sys.argv[1],encoding='utf-8'))['definitions']['Policy']['const'];g=int(sys.argv[2])\\np['timeouts'].update({k:g for k in ['lookupMilliseconds','claimMilliseconds','headMilliseconds','blobMilliseconds','rideThroughMilliseconds']});p['claim']['minimumWaitMilliseconds']=g\\nprint(json.dumps(p))",declared,String(guard)],{encoding:"utf8"});
 expect(independent.status,independent.stderr).toBe(0);
 expect(read(patient(guard))).toEqual(JSON.parse(independent.stdout));
 expect(read({BUN_OPTIONS:undefined,SEMIO_TEST_FLEET_DEADLINE_MILLISECONDS:undefined})).toEqual(fleet);
});

test("an encoded action result is read back,''')
# two machines, one after the other and at once
s = swap(s, ' const warm=events(m2);expect(count(warm,"miss"),', ' expect(slowed(m2),"no unit of the second machine was given up on").toEqual([]);\n const warm=events(m2);expect(count(warm,"miss"),')
s = swap(s, " await Promise.all([waitForUploader(m1),waitForUploader(m2)]);\n const all=", " await Promise.all([waitForUploader(m1),waitForUploader(m2)]);\n expect(slowed(m1,m2),\"neither machine gave up on a unit\").toEqual([]);\n const all=")
# refusing server: the read-only machine downloads
s = swap(s, ' expect(workspaceCompiles(reader),"a read-only machine still downloads").toEqual([]);', ' expect(slowed(writer,reader)).toEqual([]);\n expect(workspaceCompiles(reader),"a read-only machine still downloads").toEqual([]);')
# damaged blob
s = swap(s, ' const program=spawnSync(join(m2.cache,"l","l1","t","debug","app"),{encoding:"utf8"}).stdout.trim();expect(program).toBe("15");', ''' const program=spawnSync(join(m2.cache,"l","l1","t","debug","app"),{encoding:"utf8"}).stdout.trim();expect(program).toBe("15");
 const owners=stored.filter(path=>path.includes(`${"/"}ac${"/"}`)).flatMap(path=>{try{const files=decodeActionResultV1(readFileSync(path)).files;if(!files.some(file=>file.digest.hash===basename(victim)))return [];const unit=files.find(file=>file.path===fleet.manifestName)!.digest.hash;return [(JSON.parse(readFileSync(stored.find(other=>basename(other)===unit)!,"utf8")) as {crate:string}).crate];}catch{return [];}});
 const dependants:Record<string,string[]>={core:["leaf1","leaf2","app"],mac:["leaf1","leaf2","app"],leaf1:["app"],leaf2:["app"],app:[],build_script_build:[]},missed=events(m2).filter(row=>row.kind==="miss").map(row=>row.crate);
 expect(slowed(m2),"no unit was given up on").toEqual([]);expect(owners.length,"a unit owns the damaged blob "+basename(victim)).toBeGreaterThan(0);
 for(const owner of owners)expect(missed,"the owner of the damaged blob is compiled").toContain(owner);
 expect(missed.filter(name=>!owners.some(owner=>owner===name||dependants[owner]?.includes(name))),"an undamaged unit that does not build on it is served").toEqual([]);''')
# seeding, foreign compiler, embedded path
s = swap(s, ' expect((await build(m2,environment,["-p","app"])).code).toBe(0);expect(workspaceCompiles(m2)).toEqual([]);', ' expect((await build(m2,environment,["-p","app"])).code).toBe(0);expect(slowed(m2)).toEqual([]);expect(workspaceCompiles(m2)).toEqual([]);')
s = swap(s, ' const warm=events(m3);expect(count(warm,"miss")).toBe(0);', ' expect(slowed(m3)).toEqual([]);\n const warm=events(m3);expect(count(warm,"miss")).toBe(0);')
s = swap(s, ' const missed=new Set(events(m2).filter(row=>row.kind==="miss")', ' expect(slowed(m2)).toEqual([]);\n const missed=new Set(events(m2).filter(row=>row.kind==="miss")')
# time bounds
s = swap(s, "expect(Date.now()-started).toBeLessThan(10000);", "expect(Date.now()-started).toBeLessThan(stretchedBudgetMillisecondsV1(2*fleet.claim.parkMaximumMilliseconds));")
s = swap(s, "expect(Date.now()-began).toBeLessThan(6000);", "expect(Date.now()-began).toBeLessThan(stretchedBudgetMillisecondsV1(2*fleet.timeouts.lookupMilliseconds));")
s = swap(s, "expect(Date.now()-started).toBeLessThan(2500);", "expect(Date.now()-started).toBeLessThan(Math.min(stretchedBudgetMillisecondsV1(settings.timeoutMilliseconds!+fleet.timeouts.claimMilliseconds),fleet.timeouts.lookupMilliseconds));")
s = swap(s, '"without the contract the policy\'s own 3 s apply").toBeGreaterThan(2500);', '"without the contract the policy\'s own 3 s apply").toBeGreaterThan(settings.timeoutMilliseconds!+fleet.timeouts.claimMilliseconds);')
s = swap(s, "timeout:60000}", "timeout:hang}", 2)
s = swap(s, ' await new Promise(done=>setTimeout(done,150));\n const status=(await (await fetch(server.url+"/status",{headers:{authorization:"Bearer w-token"}})).json() as {claims:{waiting:number}}).claims;expect(status.waiting).toBe(1);',
         ' const claims=async()=>(await (await fetch(server.url+"/status",{headers:{authorization:"Bearer w-token"}})).json() as {claims:{waiting:number}}).claims;\n let status=await claims();for(const queued=Date.now()+hang;status.waiting<1&&Date.now()<queued;status=await claims())await new Promise(done=>setTimeout(done,20));\n expect(status.waiting).toBe(1);')
s = re.sub(r"^\},600000\);$", "},2*hang);", s, flags=re.M)
s = re.sub(r"^\},(300000|60000|30000)\);$", "},hang);", s, flags=re.M)
if re.search(r"^\},[0-9]+\);$", s, re.M):
    raise SystemExit("a literal test deadline is left")
write(TEST, s)

ledger = read(LEDGER)
line = next(row for row in ledger.split("\n") if f'"{FOLDER[len("🧰️framework/"):]}/🟦️.ts":' in row)
write(LEDGER, swap(ledger, line + "\n", ""))

json.dump({"version": 1, "id": "blob-test-stage", "lane": "agent", "title": "Fleet tests of the unit cache: hit and miss are decided by the cache, never by the clock", "after": [], "bases": dict(sorted(bases.items())), "deletes": []}, open(STAGE + "/stage.json", "w", encoding="utf8"), ensure_ascii=False, indent=2)
print("tests", len(re.findall(r'^test\("', s, re.M)), "files", list(bases))
