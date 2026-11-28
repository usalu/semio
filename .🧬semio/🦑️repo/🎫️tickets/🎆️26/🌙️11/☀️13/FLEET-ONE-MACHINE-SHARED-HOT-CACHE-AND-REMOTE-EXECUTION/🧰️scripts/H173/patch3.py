import sys
sys.path.insert(0,__file__.rsplit("/",1)[0])
exec(open(__file__.rsplit("/",1)[0]+"/patch1.py").read().split("SV=")[0])
SV="🌐️remote-cache/🖥️server/🟦️.ts";ST="🌐️remote-cache/💾️store/🟦️.ts"
edit(ST,[
 (' private heldSharedBytes=0;',' private heldSharedBytes=0;\n private lastPinned:ReadonlySet<string>=new Set();\n private overlap=new Set<string>();'),
 ('for(const hash of this.fresh)hashes.add(hash);\n','for(const hash of this.fresh)hashes.add(hash);\n  for(const hash of this.overlap)hashes.add(hash);\n  this.lastPinned=hashes;\n'),
 (' private pinSoon():void{',''' /** 🤝️ Pins, under this process, what a live predecessor of a hand-over pins (`remote-cache-live-*` of another process), so the blobs it puts until it leaves stay pinned when its pins end with it; what the predecessor no longer holds is dropped from the overlap. Answers how many digests were adopted now. */
 async adoptPeers():Promise<number>{
  const host=this.options.host;if(host===undefined||this.options.retention===undefined)return 0;
  const mine=`remote-cache-live-${process.pid}`,theirs=new Set<string>();
  for(const [hash,holder] of await readCasPinsV1(host.root,Date.now()))if(holder.startsWith("remote-cache-live-")&&holder!==mine)theirs.add(hash);
  this.overlap=new Set([...this.overlap].filter(hash=>theirs.has(hash)));
  const fresh=[...theirs].filter(hash=>!this.lastPinned.has(hash)&&!this.overlap.has(hash));
  if(fresh.length===0)return 0;
  for(const hash of fresh)this.overlap.add(hash);
  await host.pin(mine,[...this.lastPinned,...this.overlap],3600000);return fresh.length;
 }
 private pinSoon():void{'''),
])
edit(SV,[
 ('...options.startupScan===undefined?{}:{startupScan:options.startupScan},','...options.successor===true?{startupScan:"await" as const}:options.startupScan===undefined?{}:{startupScan:options.startupScan},'),
 ('let store:RemoteCacheStoreV1|undefined,timer:ReturnType<typeof setInterval>|undefined,','let store:RemoteCacheStoreV1|undefined,adoptTimer:ReturnType<typeof setInterval>|undefined,timer:ReturnType<typeof setInterval>|undefined,'),
 ('if(timer)clearInterval(timer);if(enforceTimer)','if(timer)clearInterval(timer);if(adoptTimer)clearInterval(adoptTimer);if(enforceTimer)'),
 ('  beatTimer=setInterval(','  if(options.successor===true){let adopting=false;adoptTimer=setInterval(()=>{if(adopting||closed||!owner.held)return;adopting=true;void opened.adoptPeers().catch(()=>0).finally(()=>{adopting=false;});},2000);adoptTimer.unref();}\n  beatTimer=setInterval('),
])
