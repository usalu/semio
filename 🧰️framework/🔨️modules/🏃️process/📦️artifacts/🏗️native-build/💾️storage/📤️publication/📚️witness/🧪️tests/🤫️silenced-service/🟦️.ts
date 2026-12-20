import{expect,mock,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{chmodSync,mkdtempSync,realpathSync,rmSync,symlinkSync,unlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import silence from"../../../../🍎️image/🤫️silence/🧬️schema/🔣️.json"with{type:"json"};
import witness from"../../🧬️schema/🔣️.json"with{type:"json"};
import image from"../../../../🧬️schema/🔣️.json"with{type:"json"};
import{createNativeImageVolumeSilenceSeedV1,nativeImageSeededCreateArgumentsV1}from"../../../../🍎️image/🤫️silence/🟦️.ts";
mock.module("../../../../../../../🔒️leases/🟦️.ts",()=>({checkResourceLeaseControl:()=>undefined}));
mock.module("../../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts",()=>({requireIssuedResourceControlV1:()=>undefined}));
const{observeNativeVolumeEventServiceV1}=await import("../../🍎️events/🟦️.ts");
const protocol=silence.definitions.Protocol.const,run=(program:string,args:readonly string[])=>spawnSync(program,[...args],{encoding:"utf8",env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"}});
const oracle=(service:string)=>JSON.parse(run("/usr/bin/python3",["-I","-c","import os,sys,stat,json\nd=os.lstat(sys.argv[1])\ntry:\n m=os.lstat(sys.argv[1]+'/'+sys.argv[2]);marker=stat.S_ISREG(m.st_mode) and m.st_nlink==1\nexcept OSError:\n marker=False\nprint(json.dumps({'dir':stat.S_ISDIR(d.st_mode),'mode':stat.S_IMODE(d.st_mode),'marker':marker,'uuid':os.path.exists(sys.argv[1]+'/'+sys.argv[3])}))",service,protocol.serviceMarker,protocol.uuidFile]).stdout)as{dir:boolean;mode:number;marker:boolean;uuid:boolean};
const control={}as never,observe=(root:string)=>observeNativeVolumeEventServiceV1(root,control,()=>{});

/** 🤫️ Vectors on a real small temporary image of its own: a silenced volume is its own declared state without a UUID, every other shape refuses with its facts, and a state change between two observations differs, so the census refuses it. Only the image this test attached is detached. */
test.skipIf(process.platform!=="darwin")("a silenced volume root is the declared silenced service state; every other shape refuses",async()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"semio-sv-"))),mount=join(scratch,"m"),seed=createNativeImageVolumeSilenceSeedV1(),backing=join(scratch,"i.dmg");let attached=false;
 try{
  expect(witness.definitions.Protocol.const.service.directory).toBe(protocol.serviceDirectory);expect(witness.definitions.Protocol.const.service.directoryMode).not.toBe(protocol.serviceDirectoryMode);
  const create=run("/usr/bin/hdiutil",nativeImageSeededCreateArgumentsV1(image.definitions.ImageProtocol.const.unitBytes*32,backing,seed.directory));expect(create.status,create.stderr).toBe(0);
  run("/bin/mkdir",[mount]);const attach=run("/usr/bin/hdiutil",["attach","-nobrowse","-noverify","-noautofsck","-mountpoint",mount,backing]);expect(attach.status,attach.stderr).toBe(0);attached=true;
  const service=join(mount,protocol.serviceDirectory),marker=join(service,protocol.serviceMarker);
  expect(oracle(service)).toEqual({dir:true,mode:protocol.serviceDirectoryMode,marker:true,uuid:false});
  const silenced=await observe(mount);expect(silenced).toMatchObject({kind:"silenced",directory:{mode:protocol.serviceDirectoryMode}});expect(JSON.stringify(await observe(mount))).toBe(JSON.stringify(silenced));
  chmodSync(service,0o750);expect(oracle(service).mode).toBe(0o750);await expect(observe(mount)).rejects.toThrow("mode:750");chmodSync(service,protocol.serviceDirectoryMode);
  unlinkSync(marker);symlinkSync("/dev/null",marker);expect(oracle(service).marker).toBe(false);await expect(observe(mount)).rejects.toThrow("Reserved Native service directory required");unlinkSync(marker);
  await expect(observe(mount)).rejects.toThrow("Reserved Native service directory required");writeFileSync(marker,"",{mode:protocol.markerMode});
  chmodSync(service,witness.definitions.Protocol.const.service.directoryMode);expect(oracle(service)).toEqual({dir:true,mode:witness.definitions.Protocol.const.service.directoryMode,marker:true,uuid:false});await expect(observe(mount)).rejects.toThrow();
  chmodSync(service,protocol.serviceDirectoryMode);expect(await observe(mount)).toMatchObject({kind:"silenced",directory:silenced!.directory});
  const before=JSON.stringify(await observe(mount));chmodSync(service,0o700);const failed=await observe(mount).then(()=>null,error=>error);chmodSync(service,protocol.serviceDirectoryMode);expect(failed).not.toBeNull();expect(String(failed)).not.toBe(before);
 }finally{if(attached)run("/usr/bin/hdiutil",["detach","-force",mount]);seed.dispose();rmSync(scratch,{recursive:true,force:true});}
},120000);
