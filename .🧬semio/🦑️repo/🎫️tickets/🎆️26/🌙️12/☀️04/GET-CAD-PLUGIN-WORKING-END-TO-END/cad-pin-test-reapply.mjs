const patches=[
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    "test(\"exact replay holds a cut-owned Cargo overlay through the browser child\",async()=>{",
    "for(const config of [{variant:\"gis2d\",refused:false},{variant:\"cad\",refused:false},{variant:\"cad\",refused:true}])test(`exact ${config.variant} replay and verifier refusal ${config.refused}`,async()=>{const {variant,refused}=config;"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    "overlay={root:\"/overlay\"},argv=[\"dev\",\"playground\",\"gis2d\",\"react\",\"prototype\",\"--source-cut=\"+fixture.digest];",
    "overlay={root:\"/overlay\"},pin=[\"a\".repeat(64),\"b\".repeat(64),\"c\".repeat(64)].join(\":\"),argv=[\"dev\",\"playground\",variant,\"react\",\"prototype\",...variant===\"cad\"?[\"--published-emitter\",pin]:[],\"--source-cut=\"+fixture.digest];"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    "rootDevPlaygroundRequestV1:()=>({variant:\"gis2d\",renderer:\"react\",profile:\"prototype\",sourceCut:true,sourceCutDigest:fixture.digest}),",
    "rootDevPlaygroundRequestV1:()=>({variant,renderer:\"react\",profile:\"prototype\",sourceCut:true,sourceCutDigest:fixture.digest,...variant===\"cad\"?{publishedEmitter:pin}:{}}),descriptorEmitterPinArgumentsV1:()=>({pin}),"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    "preparedRendererRequestV1:()=>false,descriptorEmitterPreparedSelectionV1:()=>undefined,",
    "preparedRendererRequestV1:()=>false,descriptorEmitterPreparedSelectionV1:(_m:unknown,pinned:boolean)=>variant===\"cad\"&&!pinned?{manifest:\"emitter/Cargo.toml\",packages:[\"emitter\"]}:undefined,verifyPreparedDescriptorEmitterV1:async(w:unknown,i:unknown,c:unknown,p:unknown,v:unknown)=>{expect([w,i,c,p,v]).toEqual([\"/live\",invocation,control,proof,{pin}]);record(\"emitter-verified\");if(refused)throw Error(\"emitter refused\");return v;},"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    "[[{manifest:\"Cargo.toml\",packages:[\"component\"]}],phase,{cut,overlay}]",
    "[[{manifest:\"Cargo.toml\",packages:[\"component\"]},...variant===\"cad\"?[{manifest:\"emitter/Cargo.toml\",packages:[\"emitter\"]}]:[]],phase,{cut,overlay}]"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    "repositoryCargoNetworkV1:()=>({}),buildComponentClosureV1:async()=>record(\"components\"),",
    "repositoryCargoNetworkV1:()=>({}),preparedBootCompleteV1:(_v:unknown,n:number)=>n===0,buildComponentClosureV1:async()=>{record(\"components\");return {failed:[]};},"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    " await run(\"/live\",invocation,argv,control,{});\n const db=",
    " if(refused){await expect(run(\"/live\",invocation,argv,control,{})).rejects.toThrow(\"emitter refused\");expect(stages).toContain(\"emitter-verified\");expect(stages).not.toContain(\"components\");expect(stages).not.toContain(\"browser\");return;}\n await run(\"/live\",invocation,argv,control,{});\n const db="
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts",
    "expect(db.query(\"select group_concat(value,'|') from json_each(?)\").values(JSON.stringify(stages))[0]![0]).toBe(fixture.stages.join(\"|\"));",
    "const expected=[...fixture.stages];if(variant===\"cad\")expected.splice(expected.indexOf(\"components\"),0,\"emitter-verified\");expect(db.query(\"select group_concat(value,'|') from json_each(?)\").values(JSON.stringify(stages))[0]![0]).toBe(expected.join(\"|\"));"
  ]
];
for(const [path,before,after] of patches){const current=await Bun.file(path).text();if(current.includes(after))continue;if(current.split(before).length!==2)throw Error("Unchanged unique patch context required: "+path);await Bun.write(path,current.replace(before,after));}
