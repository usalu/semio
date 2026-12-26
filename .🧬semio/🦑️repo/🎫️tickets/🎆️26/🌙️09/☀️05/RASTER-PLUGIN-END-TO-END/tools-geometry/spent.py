import pathlib,difflib,sys
rel='🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts'
f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
for a,b in [('readonly #jobs=new Set<bigint>();','readonly #jobs=new Map<bigint,readonly [OriginalRetainedGrant,number]>();'),
 (' started(job:bigint):void{this.#jobs.add(job)}\n settled(job:bigint):void{this.#jobs.delete(job);this.#wait=0}\n',''' started(job:bigint):void{this.#jobs.set(job,[this.#source.retainedRemaining,this.#source.fuelRemaining])}
 /** 🧮️ A settled job reports what it spent of each currency, so the stock a job needs can be read from the console. */
 settled(job:bigint):void{const before=this.#jobs.get(job);this.#jobs.delete(job);this.#wait=0;if(!before)return;const [grant,fuel]=before,left=this.#source.retainedRemaining;console.debug(`[original-stock] job ${job} spent items=${grant.maximumItems-left.maximumItems} copy=${grant.maximumCopyBytes-left.maximumCopyBytes} capacity=${grant.maximumCapacityBytes-left.maximumCapacityBytes} release=${grant.maximumReleaseBytes-left.maximumReleaseBytes} fuel=${fuel-this.#source.fuelRemaining}`)}
''')]:
    assert new.count(a)==1,(a[:60],new.count(a)); new=new.replace(a,b)
f.write_text(new,encoding='utf-8')
(pathlib.Path(sys.argv[1])/'job-spend-printed-on-l2n.patch').write_text(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+rel,'b/'+rel)),encoding='utf-8'); print('ok')
