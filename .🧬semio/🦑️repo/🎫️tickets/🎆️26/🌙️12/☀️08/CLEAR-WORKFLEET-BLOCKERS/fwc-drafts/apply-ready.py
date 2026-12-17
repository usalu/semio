import sys
p=sys.argv[1];s=open(p,encoding='utf8').read()
def rep(a,b):
    global s
    if b in s: return
    assert s.count(a)==1,a[:80]
    s=s.replace(a,b,1)
rep('''   const table=await readyReadTableV1(),entries=input.orphans''','''   const read=await readyReadTableV1();
   if(read.state==="unknown")return;
   const table=read.table,entries=input.orphans''')
rep('''windows||maximum!==undefined?input.signal:undefined).then(table=>{''','''windows||maximum!==undefined?input.signal:undefined).then(read=>{''')
rep('''    if(killed||!watching||finishing||!owns())return;
    pinnedRoot=''','''    if(killed||!watching||finishing||!owns()||read.state==="unknown")return;
    const table=read.table;
    pinnedRoot=''')
rep('''.then(second=>{
      confirming=false;if(!watching||finishing||killed||!owns()||existsSync(inflight.exitFile))return;
''','''.then(secondRead=>{
      confirming=false;if(!watching||finishing||killed||!owns()||existsSync(inflight.exitFile)||secondRead.state==="unknown")return;
      const second=secondRead.table;
''')
rep('writer?:ReadyStoreWriterV1;say(line:string):void}>):Promise<ReadyPortsV1>{','writer?:ReadyStoreWriterV1;verify?:(origin:string,text:string,signature:string)=>Promise<boolean>;say(line:string):void}>):Promise<ReadyPortsV1>{')
rep('greenVerifiedV1(greenRegistryVerifyV1({environment:input.environment,root:input.root,storeRoot:openStore()}),receipts)','greenVerifiedV1(input.verify??greenRegistryVerifyV1({root:input.root}),receipts)')
open(p,'w',encoding='utf8').write(s)
