const fs=require('node:fs'),path=require('node:path'),Ajv=require('ajv');
const read=n=>JSON.parse(fs.readFileSync(path.join(__dirname,n),'utf8')),fixture=read('native-restart-authority.cases.json'),schema=read('native-restart-authority.schema.json');if(!new Ajv().validate(schema,fixture))throw Error('fixture schema');
const decide=r=>!r.cachedOk||!r.due?'idle':r.mode==='legacy'?'restart':r.authorityCurrent&&r.digestMatches&&r.binaryMatches?'restart':'pending';
let staleOldRestart=0;for(const row of fixture.cases){const got=decide(row);if(got!==row.expected)throw Error(row.name+': '+got);if(row.mode==='native'&&row.cachedOk&&row.due&&got==='pending')staleOldRestart++;}console.log(JSON.stringify({model:'node-ajv',cases:fixture.cases.length,staleOldRestart,allMatched:true}));
