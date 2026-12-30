const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),Ajv=require('ajv');
const here=__dirname,read=n=>JSON.parse(fs.readFileSync(path.join(here,n),'utf8'));
const cases=read('native-policy-authority-cases.json'),schema=read('native-policy-authority.schema.json'),wire=read('native-policy-attestation.schema.json');
const ajv=new Ajv({strict:false}).addSchema(wire,'native-policy-attestation.schema.json'),validate=ajv.compile(schema);
const one=crypto.generateKeyPairSync('ed25519'),other=crypto.generateKeyPairSync('ed25519');
const pub=one.publicKey.export({format:'der',type:'spki'}).toString('base64url'),group='scratch-policy',issuer=group+'-server',now=1798360000000;
const baseline={version:1,group,issuer,issuedAtMs:now-1,expiresAtMs:now+15000,expected:{version:1,binarySha256:'a'.repeat(64),sourceCutSha256:'b'.repeat(64),nativeSourceDigest:'c'.repeat(64),policies:{roster:'d'.repeat(64),workerObservation:'e'.repeat(64),workerFleet:'e'.repeat(64),workerSummary:'e'.repeat(64)}}};
const rows=[];
for(const c of cases){
 const row=JSON.parse(JSON.stringify(baseline)),anchor={group,issuer,authorityKey:pub,sourceCutSha256:baseline.expected.sourceCutSha256,maximumAgeMs:30000,active:true,nowMs:now};let key=one.privateKey,label='native-policy-expected-v1';
 if(c.mode==='key')key=other.privateKey;if(c.mode==='label')label='native-wrong-document';if(c.mode==='cut')anchor.sourceCutSha256='f'.repeat(64);if(c.mode==='issuer')row.issuer='another-server';if(c.mode==='owner')row.expected.policies.workerSummary='bad';if(c.mode==='expired')anchor.nowMs=row.expiresAtMs;if(c.mode==='revoked')anchor.active=false;if(c.mode==='future')row.issuedAtMs=now+1;if(c.mode==='window')row.expiresAtMs=now+60000;
 let document=JSON.stringify(row);if(c.mode==='duplicate')document=document.replace('{"version":1,','{"version":2,"version":1,');
 const signature=crypto.sign(null,Buffer.from('semio-fleet-v1-document\n'+label+'\n'+document),key).toString('base64url');
 const parsed=JSON.parse(document),keyPublic=crypto.createPublicKey({key:Buffer.from(anchor.authorityKey,'base64url'),format:'der',type:'spki'});
 const accepted=Boolean(Buffer.byteLength(document)<=8192&&validate(parsed)&&JSON.stringify(parsed)===document&&parsed.group===anchor.group&&parsed.issuer===anchor.issuer&&anchor.issuer===anchor.group+'-server'&&parsed.expected.sourceCutSha256===anchor.sourceCutSha256&&anchor.active&&parsed.issuedAtMs<=anchor.nowMs&&anchor.nowMs<parsed.expiresAtMs&&parsed.expiresAtMs-parsed.issuedAtMs<=anchor.maximumAgeMs&&crypto.verify(null,Buffer.from('semio-fleet-v1-document\nnative-policy-expected-v1\n'+document),keyPublic,Buffer.from(signature,'base64url')));
 if(accepted!==c.accepts)throw Error(c.name+' '+accepted);rows.push({name:c.name,document,signature,anchor,accepts:c.accepts});
}
const target=path.join(here,'🗑️generated','native-policy-authority-signed-'+crypto.randomBytes(6).toString('hex')+'.json');fs.writeFileSync(target,JSON.stringify({version:1,cases:rows}),{flag:'wx',mode:0o600});console.log(JSON.stringify({fixture:target,cases:rows.length,nodeAjvAndEd25519:'passed',privateKeyPersisted:false}));
