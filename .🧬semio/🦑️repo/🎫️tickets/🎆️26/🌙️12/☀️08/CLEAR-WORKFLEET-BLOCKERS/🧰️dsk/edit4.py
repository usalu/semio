M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/"
def sub(path,pairs):
    s=open(path,encoding="utf8").read()
    for a,b in pairs:
        assert s.count(a)==1,(a[:70],s.count(a))
        s=s.replace(a,b)
    open(path,"w",encoding="utf8").write(s)
sub(M+"🟨️.mjs",[
 ('   if(ports.free()===null||ports.free()>=trigger)continue;\n','   if(typeof category.worktree!=="string"||ports.free()===null||ports.free()>=trigger||meshLedgerTreesV1(category.worktree).length===0)continue;\n'),
 ("  if(ports.cancelled()){stopped=true;break;}\n","  if(ports.cancelled()){stopped=true;if(category.mode!==\"images\"&&category.mode!==\"ledger\")continue;}\n"),
 ('row.tier===5?(before!==null&&before>=trigger?"above-reclaim-trigger":"image-held")','row.tier===5?"image-held"'),
 ("const policy=meshPolicyV1.disk,steps=[],started","const policy=meshPolicyV1.disk,steps=[],started"),
 ("{trigger,target}=meshReclaimV1(floorBytes,policy),log=","{trigger,target}=meshReclaimV1(floorBytes,policy),log="),
])
sub(M+"🧬️schema/🔣️.json",[('         "above-reclaim-trigger",\n',''),])
T=M+"🧪️tests/🟦️.ts"
sub(T,[
 ('"above-reclaim-trigger","image-held"','"image-held"'),
 (' expect(above.blocked.find(row=>row.name==="build-images")?.reason).toBe("above-reclaim-trigger");\n',' expect(above.blocked).toEqual([]);\n'),
 ("mkdirSync(join(worktree,\".cache\",\"b\",\"d\"),{recursive:true});writeFileSync(join(worktree,\".cache\",\"b\",\"d\",\"fixed.dmg\"),\"x\".repeat(40_000));",
  "mkdirSync(join(worktree,\".cache\",\"b\",\"d\"),{recursive:true});writeFileSync(join(worktree,\".cache\",\"b\",\"d\",\"fixed.dmg\"),\"x\".repeat(40_000));mkdirSync(join(worktree,\".cache\",\"t\"),{recursive:true});writeFileSync(join(worktree,\".cache\",\"t\",\"x\"),\"x\".repeat(30_000));"),
 ('expect(rows["worktree-cache"]!.bytes).toBeGreaterThanOrEqual(40_000);','expect(rows["worktree-cache"]!.bytes).toBeGreaterThanOrEqual(30_000);expect(rows["worktree-cache"]!.files).toBe(1);'),
 ("expect(result.cancelled).toBe(true);expect(result.steps).toEqual([]);","expect(result.cancelled).toBe(true);expect(result.steps.map(step=>[step.name,step.note])).toEqual([[\"worktree-cache\",\"cancelled\"]]);"),
])
