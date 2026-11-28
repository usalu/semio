import sys,json,re
exec(open(__file__.rsplit("/",1)[0]+"/patch4.py").read().split("SC=")[0])
edit("🧹️cache-gc/⌨️command/🟦️.ts",[
 ('operation:"status"|"gc"|"verify"|"dedupe";json:boolean;deep:boolean;','operation:"status"|"gc"|"verify"|"dedupe";json:boolean;deep:boolean;remote:boolean;repair:boolean;'),
 ('plain=Object.freeze(["--json","--dry-run","--deep"])','plain=Object.freeze(["--json","--dry-run","--deep","--remote","--repair"])'),
 ('let json=false,dryRun=false,deep=false;','let json=false,dryRun=false,deep=false,remote=false,repair=false;'),
 ('&&(name!=="--deep"||operation!=="gc"&&operation!=="dedupe")){if(name==="--json")json=true;else if(name==="--deep")deep=true;else dryRun=true;}','&&(name!=="--deep"||operation!=="gc"&&operation!=="dedupe")&&((name!=="--remote"&&name!=="--repair")||operation==="verify")){if(name==="--json")json=true;else if(name==="--deep")deep=true;else if(name==="--remote")remote=true;else if(name==="--repair")repair=true;else dryRun=true;}'),
 ('if(operation==="verify"&&!deep)throw Error(both("error.verify"));','if(operation==="verify"&&!deep&&!remote)throw Error(both("error.verify"));\n if(repair&&!remote)throw Error(both("error.option",{option:"--repair"}));'),
 ('return Object.freeze({operation,json,deep,dryRun,','return Object.freeze({operation,json,deep,remote,repair,dryRun,'),
 ('verify?(control:MemberScanControlV1):Promise<MemberVerifyReportV1>;','verify?(control:MemberScanControlV1):Promise<MemberVerifyReportV1>;verifyRemote?(control:Readonly<{repair:boolean;signal:AbortSignal;progress(stage:string):unknown}>):Promise<Readonly<{report:Readonly<{cancelled:boolean;partial:number;dangling:number}>;text(language:"en"|"de"):readonly string[]}>>;'),
 ('  if(parsed.operation==="verify"){\n   if(!context.verify)','''  if(parsed.operation==="verify"&&parsed.remote){
   if(!context.verifyRemote){context.write(cacheTextV1(language,"verify.unavailable"));return 1;}
   const outcome=await context.verifyRemote({repair:parsed.repair,signal:ports.signal,progress:stage=>ports.progress(stage)});
   if(parsed.json)context.write(JSON.stringify(outcome.report,null,2));else for(const line of outcome.text(language))context.write(line);
   return outcome.report.cancelled?130:!parsed.repair&&outcome.report.partial+outcome.report.dangling>0?1:0;
  }
  if(parsed.operation==="verify"){
   if(!context.verify)'''),
 ('write:writeResultLineV1,verify,leaseDirectory:directory}','write:writeResultLineV1,verify,verifyRemote:async control=>{const command=await import("../../🌐️remote-cache/⌨️command/🟦️.ts"),report=await command.verifyRemoteCacheV1({root,environment:process.env,signal:control.signal,progress:async stage=>{await control.progress(stage);}},{repair:control.repair});return {report,text:language=>command.remoteCacheVerifyTextV1(language,report)};},leaseDirectory:directory}'),
])
p=ROOT+B+"⚙️operations/🔣️catalog.json"
c=adopt("⚙️operations/🔣️catalog.json");s=open(c,encoding="utf8").read()
a='"synopsis": "cache verify --deep [--json]",\n          "flags": ["--deep", "--json"],'
assert s.count(a)==1
s=s.replace(a,'"synopsis": "cache verify (--deep | --remote [--repair]) [--json]",\n          "flags": ["--deep", "--remote", "--repair", "--json"],')
a='"description": { "en": "cache verify (required): read'
assert s.count(a)==1
i=s.index('"name": "--tasks"');j=s.rindex('{',0,i)
new='''{
      "name": "--remote",
      "value": "none",
      "operations": ["cache"],
      "description": { "en": "cache verify (instead of --deep): check every action result of the cache server's directory against the host blob store, reading the files on disk (never asking the server, whose reads drop damaged entries) and print how many are intact, partial or dangling.", "de": "cache verify (statt --deep): prüft jedes Aktionsergebnis im Verzeichnis des Cache-Servers gegen den Host-Blob-Speicher, liest die Dateien auf der Platte (fragt nie den Server, dessen Lesevorgänge beschädigte Einträge verwerfen) und gibt aus, wie viele intakt, teilweise oder hängend sind." }
    },
    {
      "name": "--repair",
      "value": "none",
      "operations": ["cache"],
      "description": { "en": "cache verify --remote: drop the partial and dangling action results (only the entries go; the blobs left are the host store's to reclaim).", "de": "cache verify --remote: verwirft die teilweisen und hängenden Aktionsergebnisse (nur die Einträge gehen; übrige Blobs räumt der Host-Speicher ab)." }
    },
    '''
s=s[:j]+new+s[j:]
open(c,"w",encoding="utf8").write(s);json.loads(s);print("ok")
