const fs=require("fs"),crypto=require("crypto"),Ajv=require("ajv");const f=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
const schema={type:"object",required:["seed","repeat","start","end","max","sha256"],properties:{seed:{type:"string"},repeat:{type:"integer",minimum:1},start:{type:"integer",minimum:0},end:{type:"integer",minimum:0},max:{type:"integer",minimum:0},sha256:{type:"string",pattern:"^[0-9a-f]{64}$"}}};const valid=new Ajv().compile(schema);if(!valid(f))throw Error(JSON.stringify(valid.errors));const source=Buffer.from(f.seed.repeat(f.repeat));if(f.end>source.length||f.start>f.end||f.end-f.start>f.max)throw Error("invalid extent");const bytes=source.subarray(f.start,f.end),digest=crypto.createHash("sha256").update(bytes).digest("hex");if(digest!==f.sha256)throw Error("digest mismatch");console.log(`AJV + Node Buffer/SHA-256: ${bytes.length} bytes, ${digest}`);

const placed=Buffer.concat([Buffer.alloc(3),Buffer.alloc(1),bytes]);if(placed.length!==16994||!placed.subarray(4).equals(bytes))throw Error("physical placement mismatch");console.log(`Node Buffer placement: offset 4, staged ${placed.length-3} bytes`);

const input={position:0,buffer:1,byteOffset:4,byteLength:bytes.length,restoring:false};if(input.byteOffset+input.byteLength!==3+(placed.length-3))throw Error("mutation draft extent mismatch");console.log(`Node typed view draft: ${JSON.stringify(input)}`);

const pair={buffer:1,create:false,sourceBytes:placed.length-3,byteMutations:Math.ceil((placed.length-3)/(16*1024*1024)),finalLength:placed.length,viewPosition:0};if(pair.byteMutations!==1||pair.finalLength!==16994)throw Error("paired plan mismatch");console.log(`Node paired mutation plan: ${JSON.stringify(pair)}`);

for(const length of [1,16777216,16777217,33554432,33554433]){let left=length,count=0;while(left){left-=Math.min(left,16777216);count++}if(count!==Math.ceil(length/16777216))throw Error("chunk boundary mismatch")}console.log("Node append chunk boundaries: 5 cases passed");

if(placed.subarray(3,6).toString("base64")!=="AGRl")throw Error("append quantum mismatch");console.log("Node Buffer first append quantum: AGRl");

const payload=placed.subarray(3).toString("base64");if(payload.length!==22656||!Buffer.from(payload,"base64").equals(placed.subarray(3)))throw Error("append payload mismatch");console.log(`Node append payload round-trip: ${payload.length} characters`);
