M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/"
def sub(path,pairs):
    s=open(path,encoding="utf8").read()
    for a,b in pairs:
        assert s.count(a)==1,(a[:70],s.count(a))
        s=s.replace(a,b)
    open(path,"w",encoding="utf8").write(s)
sub(M+"🟨️.d.mts",[
 ("reached: boolean; steps: MeshRowV1[];","reached: boolean; cancelled?: boolean; steps: MeshRowV1[];"),
 ("  nested?(mount: string): readonly string[];\n}","  nested?(mount: string): readonly string[];\n  alive?(pid: number): boolean;\n}"),
 ("/** 🖼️ Retires build images below the hard floor, least recently written first, never a held or recently written one. */",
  "/** 🎯️ The reclaim thresholds derived from the hard floor: collect retires images and ledger trees below `trigger` until `target`. */\nexport function meshReclaimV1(floorBytes?: number, policy?: MeshRowV1): Readonly<{ trigger: number; target: number }>;\n/** 🗃️ The collectable ledger trees of the worktree cache (native, tree, quiet or pid custody). */\nexport function meshLedgerTreesV1(worktree: string, ledger?: readonly string[]): MeshRowV1[];\n/** 🗂️ Removes the unheld, aged, rebuildable entries of the ledger trees; stops when cancelled or the deadline passes. */\nexport function meshCollectLedgerV1(directory: string, worktree: string, nowMs: number, deadline: number, ports: MeshImagePortsV1, cancelled: () => boolean): Readonly<{ bytes: number; files: number; note?: string }>;\n/** 🖼️ Retires build images below the reclaim trigger, least recently written first, never a held or recently written one. */"),
])
T=M+"🧪️tests/🟦️.ts"
sub(T,[
 ("meshCollectV1,meshGateV1,","meshCollectV1,meshReclaimV1,meshLedgerTreesV1,meshGateV1,"),
 ('"above-image-floor","image-held"','"above-reclaim-trigger","image-held"'),
 ("const easy=meshCollectV1(directory,\"macos\",environment,0);","const easy=meshCollectV1(directory,\"macos\",environment,0,Date.now(),{free:()=>100*2**30});"),
 ("const above=meshCollectV1(directory,\"macos\",environment,24*GIB,Date.now(),ports(20*GIB));","const above=meshCollectV1(directory,\"macos\",environment,24*GIB,Date.now(),ports(30*GIB));"),
 ('toBe("above-image-floor")','toBe("above-reclaim-trigger")'),
 ('const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\\n").map(line=>JSON.parse(line));','const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\\n").map(line=>JSON.parse(line)).filter((row:{state:string})=>row.state!=="step");'),
])
