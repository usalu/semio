import {expect,test} from 'bun:test';
import {compactResultCaptureV1,compactResultOutcomeV1,COMPACT_RESULT_PREFIX_V1} from './compact-result-contract.ts';
import rows from './compact-attribution-vectors.json' with {type:'json'};
import Ajv from 'ajv';
import schema from './compact-attribution.schema.json' with {type:'json'};
test('structured receipt schema is closed',()=>{const check=new Ajv({strict:true}).compile(schema),receipt=rows[0]!.input.receipt;expect(check(receipt)).toBe(true);expect(check({...receipt,extra:1})).toBe(false);});
test('captured child result feeds the compact decision',()=>{
 for(const row of rows){const x=row.input;if(x.termination!==null||x.exitCode!==0)continue;const capture=compactResultCaptureV1(x.nonce);expect(capture.line('ordinary progress')).toBe(false);if(x.receipt!==null)expect(capture.line(COMPACT_RESULT_PREFIX_V1+JSON.stringify(x.receipt))).toBe(true);expect(compactResultOutcomeV1({transport:capture.finish(),image:x.image,usefulBytes:x.usefulBytes}),row.name).toBe(row.expected.outcome);}
});
test('duplicate and excessive result frames are refused',()=>{
 const nonce='a'.repeat(32),capture=compactResultCaptureV1(nonce),frame=COMPACT_RESULT_PREFIX_V1+JSON.stringify({version:1,kind:'semio.cache.idle-compaction-result',nonce,entries:[]});capture.line(frame);capture.line(frame);expect(capture.finish()).toBeUndefined();const large=compactResultCaptureV1(nonce);large.line(COMPACT_RESULT_PREFIX_V1+'x'.repeat(17000));expect(large.finish()).toBeUndefined();
});
test('non-callable toString in received JSON fails closed',()=>{
 const nonce='a'.repeat(32),receipt={version:1,kind:'semio.cache.idle-compaction-result',nonce,entries:[{image:'rust',scope:{toString:0},result:'busy'}]};
 expect(compactResultOutcomeV1({transport:{nonce,receipt},image:'rust',usefulBytes:1})).toBe('failed');
});
