const fs=require("fs"), Ajv=require("ajv");
const data=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
const schema={type:"object",required:["cases"],properties:{cases:{type:"array",items:{type:"object",required:["name","document","expected"],properties:{name:{type:"string"},document:{type:"object",required:["asset"],properties:{asset:{type:"object",required:["version"],properties:{version:{const:"2.0"}}}}},expected:{type:["string","null"]}}}}}};
const valid=new Ajv().compile(schema);if(!valid(data))throw Error(JSON.stringify(valid.errors));
function check(d){const arr=k=>d[k]||[], bad=(n,l)=>n!=null&&n>=l;
 for(const t of arr("textures"))if(bad(t.source,arr("images").length)||bad(t.sampler,arr("samplers").length))return "/textures";
 for(const i of arr("images"))if(bad(i.bufferView,arr("bufferViews").length))return "/images";
 for(const a of arr("accessors"))if([a.bufferView,a.sparse?.indices?.bufferView,a.sparse?.values?.bufferView].some(x=>bad(x,arr("bufferViews").length)))return "/accessors";
 for(const s of arr("skins"))if(bad(s.inverseBindMatrices,arr("accessors").length))return "/skins";
 for(const a of arr("animations")){for(const s of a.samplers||[])if(bad(s.input,arr("accessors").length)||bad(s.output,arr("accessors").length))return "/animations";for(const c of a.channels||[])if(bad(c.sampler,(a.samplers||[]).length))return "/animations";}return null;}
for(const c of data.cases){const got=check(c.document);if(got!==c.expected)throw Error(`${c.name}: ${got} != ${c.expected}`)}console.log(`AJV schema and independent JavaScript oracle: ${data.cases.length} cases passed`);
