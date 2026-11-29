import json, os, re, sys
SP = "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H238/stage/tree"
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
def path(rel): return os.path.join(SP, L, rel)
def edit(rel, old, new, count=1):
    p = path(rel); s = open(p, encoding="utf8").read()
    if s.count(old) != count: sys.exit("anchor count %d != %d in %s: %s" % (s.count(old), count, rel, old[:60]))
    open(p, "w", encoding="utf8").write(s.replace(old, new))
LO = "🧼️workspace-cleanup/🏠️local-outputs/"
edit(LO + "🧬️schema/🔣️.json", '"pressureIdleMilliseconds": 1800000,', '"pressureIdleMilliseconds": 1800000,\n        "openPressureIdleMilliseconds": 86400000,\n        "openPressureMinimumBytes": 1073741824,')
edit(LO + "🧬️schema/🔣️.json", '"open-ticket", "unknown-ticket"', '"open-ticket", "open-pressure", "unknown-ticket"')
edit(LO + "🧬️schema/🔣️.json",
 '"reason.open-ticket": { "en": "its ticket is open; the output of an open ticket is never touched", "de": "das Ticket ist offen; Ausgaben eines offenen Tickets werden nie angerührt" },',
 '"reason.open-ticket": { "en": "its ticket is open; the output of an open ticket is kept unless the volume is short of space and the folder is big and long idle", "de": "das Ticket ist offen; Ausgaben eines offenen Tickets bleiben, außer das Volume ist knapp und der Ordner ist groß und lange ungenutzt" },\n          "reason.open-pressure": { "en": "the volume is short of space and this folder of an open ticket is big, long idle and held by no process; nobody else keeps a copy of local output", "de": "das Volume ist knapp und dieser Ordner eines offenen Tickets ist groß, lange ungenutzt und von keinem Prozess belegt; lokale Ausgaben hat sonst niemand als Kopie" },')
edit(LO + "🟦️.ts",
 ' if(input.status==="open")return{allow:false,reason:"open-ticket"};\n if(input.status==="unknown")return{allow:false,reason:"unknown-ticket"};\n if(input.holders===null)return{allow:false,reason:"holders-unknown"};\n if(input.holders.length>0)return{allow:false,reason:"held"};\n',
 ' if(input.status==="unknown")return{allow:false,reason:"unknown-ticket"};\n if(input.status==="open"&&!(input.pressure&&input.bytes>=policy.openPressureMinimumBytes&&input.idleMs>=policy.openPressureIdleMilliseconds))return{allow:false,reason:"open-ticket"};\n if(input.holders===null)return{allow:false,reason:"holders-unknown"};\n if(input.holders.length>0)return{allow:false,reason:"held"};\n if(input.status==="open")return{allow:true,reason:"open-pressure"};\n')
edit(LO + "🟦️.ts", "an output of an open or unknown ticket is never removed, a folder", "an output of an unknown ticket is never removed, one of an open ticket only under pressure when it is big (`openPressureMinimumBytes`) and idle for `openPressureIdleMilliseconds`, a folder")
edit(LO + "🧪️tests/🐍️.py",
 '    if row["status"] == "open":\n        return False, "open-ticket"\n    if row["status"] == "unknown":\n        return False, "unknown-ticket"\n',
 '    if row["status"] == "unknown":\n        return False, "unknown-ticket"\n    if row["status"] == "open" and not (row["pressure"] and row["bytes"] >= POLICY["openPressureMinimumBytes"] and row["idleMs"] >= POLICY["openPressureIdleMilliseconds"]):\n        return False, "open-ticket"\n')
edit(LO + "🧪️tests/🐍️.py", '        return False, "held"\n    if row["pressure"]:', '        return False, "held"\n    if row["status"] == "open":\n        return True, "open-pressure"\n    if row["pressure"]:')
fx = path(LO + "🧪️tests/🧫️fixtures/🔣️.json"); d = json.load(open(fx, encoding="utf8"))
GiB, DAY = 2**30, 86400000
for row in d["decisions"]:
    if row["name"] == "open ticket under pressure and big":
        row["name"] = "open ticket under pressure, big and idle for a month"; row["allow"] = True; row["reason"] = "open-pressure"
def case(name, status, holders, idle, size, pressure, allow, reason):
    return {"name": name, "input": {"status": status, "holders": holders, "idleMs": idle, "bytes": size, "pressure": pressure}, "allow": allow, "reason": reason}
d["decisions"] += [
 case("open ticket, big and long idle, volume not short", "open", [], 30 * DAY, 5 * GiB, False, False, "open-ticket"),
 case("open ticket under pressure, small", "open", [], 30 * DAY, 100, True, False, "open-ticket"),
 case("open ticket under pressure, big, idle one hour", "open", [], 3600000, 5 * GiB, True, False, "open-ticket"),
 case("open ticket at both limits exactly", "open", [], DAY, GiB, True, True, "open-pressure"),
 case("open ticket one byte below the size limit", "open", [], DAY, GiB - 1, True, False, "open-ticket"),
 case("open ticket one millisecond below the idle limit", "open", [], DAY - 1, GiB, True, False, "open-ticket"),
 case("open ticket qualified but held by a live process", "open", [4242], 30 * DAY, 5 * GiB, True, False, "held"),
 case("open ticket qualified but processes unknown", "open", None, 30 * DAY, 5 * GiB, True, False, "holders-unknown"),
 case("unknown ticket under pressure, big and long idle", "unknown", [], 30 * DAY, 5 * GiB, True, False, "unknown-ticket"),
]
json.dump(d, open(fx, "w", encoding="utf8"), ensure_ascii=False, indent=2); open(fx, "a").write("\n")
edit(LO + "🧪️tests/🟦️.ts",
 'test("an open or unknown ticket is never removable, whatever the idle time, size and pressure",()=>{\n for(const status of["open","unknown"]as const)for(const pressure of[false,true])for(const idleMs of[0,policy.idleMilliseconds,10**12])for(const bytes of[0,policy.bigBytes,10**13])\n  expect(decideLocalOutputRemovalV1({status,holders:[],idleMs,bytes,pressure}).allow).toBe(false);\n});',
 'test("an unknown ticket is never removable, and an open one only under pressure when big and long idle, whatever else holds",()=>{\n for(const status of["open","unknown"]as const)for(const pressure of[false,true])for(const idleMs of[0,policy.idleMilliseconds,10**12])for(const bytes of[0,policy.bigBytes,10**13]){\n  const want=status==="open"&&pressure&&bytes>=policy.openPressureMinimumBytes&&idleMs>=policy.openPressureIdleMilliseconds;\n  expect(decideLocalOutputRemovalV1({status,holders:[],idleMs,bytes,pressure}).allow,`${status} ${pressure} ${idleMs} ${bytes}`).toBe(want);\n  expect(decideLocalOutputRemovalV1({status,holders:[1],idleMs,bytes,pressure}).allow).toBe(false);\n }\n});')
TG = "🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/"
edit(TG + "🟦️.ts", 'reason==="pressure"?"sweep.pressure":"sweep.age"', 'reason==="pressure"||reason==="open-pressure"?"sweep.pressure":"sweep.age"')
edit(TG + "🟦️.ts", 'shortest=pressure?LOCAL_OUTPUT_POLICY_V1.pressureIdleMilliseconds:LOCAL_OUTPUT_POLICY_V1.bigIdleMilliseconds;', 'shortest=pressure?LOCAL_OUTPUT_POLICY_V1.pressureIdleMilliseconds:LOCAL_OUTPUT_POLICY_V1.bigIdleMilliseconds,openLimit=LOCAL_OUTPUT_POLICY_V1.openPressureIdleMilliseconds;')
edit(TG + "🟦️.ts", '  if(status!=="closed"){\n', '  if(status==="unknown"||status==="open"&&!pressure){\n')
edit(TG + "🟦️.ts", 'ticketGeneratedIdleV1(folder,at-shortest,', 'ticketGeneratedIdleV1(folder,at-(status==="open"?openLimit:shortest),')
edit(TG + "🟦️.ts", ' * @see ./🧪️tests/🟦️.ts */\nexport async function sweepTicketGeneratedV1', ' * @see ./🧪️tests/🟦️.ts */\nexport async function sweepTicketGeneratedV1')
edit(TG + "🟦️.ts", "An open ticket and a ticket without a readable manifest are never touched, whatever the age.", "A ticket without a readable manifest is never touched, an open ticket only while the volume is short and the folder is big and long idle (`open-pressure`), whatever else.")
TT = TG + "🧪️tests/🟦️.ts"
edit(TT, 'import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";', 'import{closeSync,existsSync,ftruncateSync,mkdirSync,mkdtempSync,openSync,readFileSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";')
s2 = open(path(TT), encoding="utf8").read()
marker = 'test("a short volume shortens the idle limit'
new = '''test("an open ticket loses a big, long idle folder only while the volume is short, never a small or recent one or one a process holds",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ticket-generated-open-")),base=join(root,".🧬semio",ticket);
 try{
  const make=(name:string,hoursAgo:number,size:number)=>{
   const folder=join(base,name,"🗑️generated"),file=join(folder,"image.bin");mkdirSync(folder,{recursive:true});
   const handle=openSync(file,"w");ftruncateSync(handle,size);closeSync(handle);
   const when=(NOW-hoursAgo*HOUR)/1000;utimesSync(file,when,when);utimesSync(folder,when,when);
   writeFileSync(join(base,name,"🎫️ticket.json"),JSON.stringify({status:"open"}));
   utimesSync(join(base,name),when,when);
  };
  make("BIG",48,2*2**30);make("SMALL",48,2**20);make("RECENT",2,2*2**30);
  const short={freeBytes:16*2**30,totalBytes:475*2**30},calm={freeBytes:200*2**30,totalBytes:475*2**30};
  const by=(rows:readonly{path:string;state:string;reason?:string}[])=>Object.fromEntries(rows.map(row=>[row.path.split("/")[6],[row.state,row.reason]]));
  const dry=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>calm});
  expect(by(dry)).toEqual({BIG:["kept","open-ticket"],SMALL:["kept","open-ticket"],RECENT:["kept","open-ticket"]});
  const held=await sweepTicketGeneratedV1(root,{audit:()=>{},now:()=>NOW,volume:()=>short,holders:async()=>[4242]});
  expect(by(held)).toEqual({BIG:["kept","held"],SMALL:["kept","open-ticket"],RECENT:["kept","recent"]});
  const lines:string[]=[],real=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short,report:line=>lines.push(line)});
  expect(by(real)).toEqual({BIG:["removed","open-pressure"],SMALL:["kept","open-ticket"],RECENT:["kept","recent"]});
  expect(existsSync(join(base,"BIG/🗑️generated"))).toBe(false);
  expect(existsSync(join(base,"BIG/🎫️ticket.json"))).toBe(true);
  expect(existsSync(join(base,"SMALL/🗑️generated/image.bin"))).toBe(true);
  expect(existsSync(join(base,"RECENT/🗑️generated/image.bin"))).toBe(true);
  expect(lines.length).toBe(1);expect(lines[0]).toContain(" / ");expect(lines[0]).toContain("16 GiB");
 }finally{rmSync(root,{recursive:true,force:true});}
});

'''
assert s2.count(marker) == 1
open(path(TT), "w", encoding="utf8").write(s2.replace(marker, new + marker))
RY = "🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts"
edit(RY, 'import{createTicketGeneratedSweepV1}from"./🧹️ticket-generated/🟦️.ts";', 'import{createTicketGeneratedSweepV1,sweepTicketGeneratedV1}from"./🧹️ticket-generated/🟦️.ts";')
edit(RY, '    const outcome=await recoverNeedV1({facts:reading,needBytes:request.short.needed*1048576,writers,language:"both",report:request.report,signal:request.signal});\n    return{fits:outcome.verdict!=="refuse",consumers:outcome.consumers};\n   },\n   sweep:',
 '    if(!image&&request.short.resource==="space"){const row=facts(request.short.path);try{await sweepTicketGeneratedV1(input.root,{language:"both",report:request.report,signal:request.signal,volume:()=>row===null||row.freeBytes===null?null:{freeBytes:row.freeBytes,totalBytes:row.totalBytes??null}});}catch(error){if(request.signal.aborted)throw error;request.report(`sweeping the ticket output failed (${String((error as Error)?.message??error).slice(0,200)}) / Aufräumen der Ticket-Ausgaben fehlgeschlagen`);}}\n    const outcome=await recoverNeedV1({facts:reading,needBytes:request.short.needed*1048576,writers,language:"both",report:request.report,signal:request.signal});\n    return{fits:outcome.verdict!=="refuse",consumers:outcome.consumers};\n   },\n   sweep:')
