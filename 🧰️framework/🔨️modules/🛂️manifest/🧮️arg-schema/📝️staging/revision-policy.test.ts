import {expect,test} from 'bun:test';
import Ajv from 'ajv/dist/2020';
import schema from './🔣️.json';
import cases from './revision-policy-cases.json';
import {stagedRevisionAdmitted,type StagedRevisionPolicy} from './🟦️.ts';

test('staged revision policy matches neutral cases and independent schema',()=>{
 const ajv=new Ajv({strict:true});const validate=ajv.compile({$schema:schema.$schema,$defs:schema.$defs,$ref:'#/$defs/ActionStaging'});
 for(const row of cases.cases){expect(validate({bodyKey:'form',revisionPolicy:row.policy})).toBe(true);expect(stagedRevisionAdmitted(row.policy as StagedRevisionPolicy,row.base,row.current),row.id).toBe(row.accepted);}
 expect(validate({bodyKey:'form',revisionPolicy:'unknown'})).toBe(false);
});
