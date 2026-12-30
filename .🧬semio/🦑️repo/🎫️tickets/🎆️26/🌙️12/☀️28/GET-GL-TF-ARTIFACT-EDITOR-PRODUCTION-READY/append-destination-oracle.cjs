const fs=require("fs"), Ajv=require("ajv");
const data=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
const array={type:"array",items:{type:"integer",minimum:0}};
const schema={type:"object",required:["cases"],properties:{cases:{type:"array",items:{type:"object",required:["name","declared","rows","result"],properties:{name:{type:"string"},declared:array,rows:array,result:{enum:["create","existing","unavailable"]},index:{type:"integer",minimum:0},length:{type:"integer",minimum:0}}}}}};
const valid=new Ajv().compile(schema);if(!valid(data))throw Error(JSON.stringify(valid.errors));
for(const c of data.cases){const index=c.declared.findIndex((length,i)=>i<c.rows.length&&c.rows[i]===length);const result=index>=0?"existing":c.declared.length===0&&c.rows.length===0?"create":"unavailable";if(result!==c.result||(result==="existing"&&(c.index!==index||c.length!==c.declared[index])))throw Error(c.name);}
console.log(`AJV schema and independent JavaScript oracle: ${data.cases.length} cases passed`);
