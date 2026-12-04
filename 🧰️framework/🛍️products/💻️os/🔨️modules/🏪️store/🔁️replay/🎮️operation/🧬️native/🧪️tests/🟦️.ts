import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv from 'ajv';
import {Database} from 'bun:sqlite';
import {applyPatch,type Operation} from 'fast-json-patch';
/** 🔚️ Independent SQLite balances the local alias and the canceled mutation Source at every admitted frontier. */
export function verifyMutationSourceCancellation(): void {
 const law = JSON.parse(readFileSync(new URL('../../🌱️derived/🧪️tests/🧫️fixtures/🔣️.json', import.meta.url), 'utf8'));
 const schema = JSON.parse(readFileSync(new URL('../../🌱️derived/🧬️schema/🔣️.json', import.meta.url), 'utf8'));
 const valid = new Ajv({strict: true}).compile(schema);
 assert(valid(law), JSON.stringify(valid.errors));
 const {fundedFrontiers, expected} = law.sourceCancellation;
 const db = new Database(':memory:');
 try {
  const balances = db.query(`
   WITH RECURSIVE frontiers(turn) AS (SELECT 0 UNION ALL SELECT turn + 1 FROM frontiers WHERE turn + 1 < ?1),
   receipts(turn, owner, change) AS (
    SELECT turn, 'issuer', 1 FROM frontiers UNION ALL
    SELECT turn, 'source', 1 FROM frontiers UNION ALL
    SELECT turn, 'source', -1 FROM frontiers WHERE ?2
   )
   SELECT SUM(change) AS issuerAliases, SUM(CASE WHEN owner = 'source' THEN change ELSE 0 END) = 0 AS terminal
   FROM receipts GROUP BY turn ORDER BY turn
  `);
  const closed = balances.all(fundedFrontiers, 1) as {issuerAliases: number, terminal: number}[];
  assert.equal(closed.length, fundedFrontiers);
  for (const row of closed) assert.deepEqual({...row, terminal: Boolean(row.terminal)}, expected);
  for (const row of balances.all(fundedFrontiers, 0)) assert.deepEqual(row, {issuerAliases: 2, terminal: 0});
 } finally { db.close(); }
}

/** 🧪️ Independent JSONPatch calculation admits portable semantic preview laws. */
export function verifyNativeSemanticPreparation():void{
 verifyMutationSourceCancellation();
 const law=JSON.parse(readFileSync(new URL('../../🌱️derived/🧪️tests/🧫️fixtures/🔣️.json',import.meta.url),'utf8')) as {independentAxes:{copyBytes:number,capacityBytes:number,copyGrant:number,capacityGrant:number,ownershipCeiling:number,admitted:boolean},contracts:string[],cases:{name:string,base:{n:number},patch:Operation[],after:{n:number},mode:string,accepted:boolean}[]};
 const schema=JSON.parse(readFileSync(new URL('../../🌱️derived/🧬️schema/🔣️.json',import.meta.url),'utf8'));
 const valid=new Ajv({strict:true}).compile(schema);assert(valid(law),JSON.stringify(valid.errors));
 const custody=(law as typeof law & {retirementCustody:{unfunded:string,missingControl:string,foreignControl:string,preservesProgress:boolean}}).retirementCustody;assert.deepEqual(custody,{unfunded:"Progress",missingControl:"UnsupportedOwner",foreignControl:"OwnershipLimit",preservesProgress:true});
 for(const row of law.cases){const calculated=applyPatch(structuredClone(row.base),row.patch,true,false).newDocument;assert.deepEqual(calculated,row.after,row.name);}
 for(const required of ['original-issuer','generation-fence','revision-fence','one-paid-item','independent-copy-capacity','independent-release','cancel-closes-before-handoff','original-installed-factory','no-cold-semantic-fallback'])assert(law.contracts.includes(required));
 const birthUrl=new URL('../../../../🔗️read/🔒️registry/🌱️birth/',import.meta.url);const birth=JSON.parse(readFileSync(new URL('../../../../../../../../🔨️modules/🌱️value/📸️snapshot/👁️read/🧪️tests/🧫️fixtures/🔣️.json',import.meta.url),'utf8')).registryBirth as {capacity:number,freePage:number,slotPage:number,generationPage:number,copyQuantum:number,cancelAt:number[],queue:{issue:number,return:number[],next:number[]}[]};const birthSchema=JSON.parse(readFileSync(new URL('🧬️schema/🔣️.json',birthUrl),'utf8'));const validBirth=new Ajv({strict:true}).compile(birthSchema);assert(validBirth(birth),JSON.stringify(validBirth.errors));assert.equal((birth as typeof birth & {maximumBirthWork:number}).maximumBirthWork,1);assert.equal((birth as typeof birth & {zeroWorkHasNoEffects:boolean}).zeroWorkHasNoEffects,true);const queueDb=new Database(':memory:');try{queueDb.run('CREATE TABLE queue(position INTEGER PRIMARY KEY,slot INTEGER)');for(const row of birth.queue){queueDb.run('DELETE FROM queue');let position=0;const push=queueDb.query('INSERT INTO queue(position,slot)VALUES(?,?)');for(let slot=row.issue;slot<birth.capacity;slot++)push.run(position++,slot);for(const slot of row.return)push.run(position++,slot);const expected=(queueDb.query('SELECT slot FROM queue ORDER BY position LIMIT ?').all(row.next.length) as {slot:number}[]).map(x=>x.slot);assert.deepEqual(expected,row.next);}}finally{queueDb.close();}
 const db=new Database(':memory:');try{const a=law.independentAxes;const result=db.query('select ?<=? and ?<=? admitted').get(a.copyBytes,a.copyGrant,a.capacityBytes,a.capacityGrant)as{admitted:number};assert.equal(Boolean(result.admitted),a.admitted);assert(a.copyBytes+a.capacityBytes>a.copyGrant);assert.equal((db.query('select ?<=? and ?<=? admitted').get(a.copyBytes,a.copyBytes-1,a.capacityBytes,a.capacityGrant)as{admitted:number}).admitted,0);assert.equal((db.query('select ?<=? and ?<=? admitted').get(a.copyBytes,a.copyGrant,a.capacityBytes,a.capacityBytes-1)as{admitted:number}).admitted,0);}finally{db.close();}
}
