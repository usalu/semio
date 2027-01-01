const fs=require("node:fs"),path=require("node:path"),_=require("lodash"),Ajv=require("ajv/dist/2020");
const read=n=>JSON.parse(fs.readFileSync(path.join(__dirname,"site",n),"utf8"));
const rows=read("raster-preparation-owner.json"),valid=new Ajv().compile(read("raster-preparation-owner.schema.json"));if(!valid(rows))throw Error(JSON.stringify(valid.errors));
for(const r of rows){const alias=r.grant,accept=alias&&_.isEqual(r.owner,r.pendingOwner)&&_.isEqual(r.snapshot,r.lease),retired=!alias||r.retireGrant;if(!_.isEqual({alias,accept,retired},_.pick(r,["alias","accept","retired"])))throw Error(r.name)}
console.log(rows.length+" owner, source and retirement cases agree with lodash");
