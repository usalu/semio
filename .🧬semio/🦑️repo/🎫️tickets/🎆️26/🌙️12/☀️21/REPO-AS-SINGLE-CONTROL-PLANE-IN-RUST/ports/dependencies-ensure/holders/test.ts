test("every link beside a checkout pins the generation it leads into, as an independent walk of all links finds it",()=>{
 if(process.platform==="win32")return;
 for(const row of fixture.cases.holders){
  const scratch=realpathSync(mkdtempSync(join(tmpdir(),"dgh-"))),store=join(scratch,"store"),checkout=join(scratch,"checkout"),environment={SEMIO_LAND_CACHE:join(scratch,"beside")},overlay=checkoutShortParentV1(checkout,environment);
  try{
   mkdirSync(checkout,{recursive:true});
   for(const [path,offsets] of Object.entries(row.stamps as Record<string,string[]>)){mkdirSync(dirname(join(overlay,path)),{recursive:true});writeFileSync(join(overlay,path),JSON.stringify({version:1,offsets}));}
   for(const link of row.links){const at=join(link.at==="checkout"?checkout:overlay,link.path),target=join(store,"j",K(link.key),"node_modules");mkdirSync(target,{recursive:true});mkdirSync(dirname(at),{recursive:true});symlinkSync(target,at);}
   mkdirSync(join(store,"j"),{recursive:true});
   const consumer={version:1,purpose:"dependency-consumer",root:checkout,atMs:0,rows:[{scope:".",generation:G("0"),links:row.recorded}]} as const;
   const walked=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️.py")],{input:JSON.stringify({walk:{store,roots:[checkout,overlay]}}),encoding:"utf8"});
   expect(walked.status,walked.stderr).toBe(0);
   const found=readDependencyLinkedKeysV1(store,[consumer],environment);
   expect(found,row.name).toEqual(JSON.parse(walked.stdout));
   expect(found,row.name).toEqual([...new Set(row.links.map(link=>K(link.key)))].sort());
  }finally{rmSync(scratch,{recursive:true,force:true});}
 }
});
