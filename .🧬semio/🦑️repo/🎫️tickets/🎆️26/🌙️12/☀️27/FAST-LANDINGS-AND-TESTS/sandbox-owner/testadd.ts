
/** 🗂️ Builds the folders of one level case below a fresh sandbox parent and dates them, the deepest first. */
function invented(rows:readonly Readonly<{folders:Readonly<Record<string,Readonly<{owner?:object;text?:string;ageMilliseconds:number}>|undefined>>;image:string}>[],now:number):string{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"stranded-")));
 for(const row of rows){
  for(const [folder,facts] of Object.entries(row.folders)){if(!facts)continue;mkdirSync(join(root,folder),{recursive:true});const text=facts.text??(facts.owner===undefined?undefined:JSON.stringify(facts.owner));if(text!==undefined)writeFileSync(join(root,folder,layout.owner),text);}
  mkdirSync(dirname(join(root,row.image)),{recursive:true});writeFileSync(join(root,row.image),"");
 }
 for(const row of rows)for(const [folder,facts] of Object.entries(row.folders).sort((left,right)=>right[0].length-left[0].length)){if(!facts)continue;const at=new Date(now-facts.ageMilliseconds);utimesSync(join(root,folder),at,at);}
 return root;
}

test("the owner of an image is looked for where the layout writes it, as python finds it too",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures/🗂️levels.json"),String(layout.ownerDepth)],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as string[][],now=Date.now();
 for(const [index,row] of levels.cases.entries()){
  const rows=[row,..."beside" in row?[row.beside!]:[]],root=invented(rows,now),released:string[]=[];
  try{
   detachStrandedDiskImagesV1(root,{graceMilliseconds:levels.graceMilliseconds,now,alive:pid=>levels.alive.includes(pid),attached:()=>rows.map(item=>({image:join(root,item.image),target:dirname(join(root,item.image)),device:""})),detach:(_target,image)=>{released.push(relative(root,image));return true;}});
   expect(released,row.name).toEqual(expected[index]!);
   expect(released.includes(row.image),row.name).toBe(row.stranded);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a test sandbox carries its owner file at the depth the layout names",()=>{
 const parent=realpathSync(mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","od-")));
 const sandbox=createTestSandboxV1({route:"owner-depth",parent,heartbeat:false,reclaim:false,disposeAtTestEnd:false,session:{id:"owner-depth",worktree:parent,resources:{tests:{root:"abcdef"}}} as never});
 try{
  expect(relative(testSandboxParentV1(parent),sandbox.root).split(sep).length).toBe(layout.ownerDepth);
  expect(existsSync(join(sandbox.root,layout.owner))).toBe(true);
 }finally{sandbox.dispose();rmSync(parent,{recursive:true,force:true});}
});
