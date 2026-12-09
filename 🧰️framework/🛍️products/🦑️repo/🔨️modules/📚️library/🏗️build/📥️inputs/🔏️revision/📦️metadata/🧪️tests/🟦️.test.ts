import {test,expect} from 'bun:test';
import Ajv from 'ajv';
import schema from '../🧬️schema/🔣️.json';
import fixture from './🧫️fixtures/🔣️.json';
import {encodeCapturedMetadataV1,decodeCapturedMetadataV1} from '../🟨️.mjs';

test('captured metadata wire is bounded and agrees with Python gzip',()=>{
 const validate=new Ajv({strict:true}).compile(schema),wire=encodeCapturedMetadataV1(fixture.value);
 expect(validate(wire)).toBe(true);
 expect(decodeCapturedMetadataV1(wire)).toEqual(fixture.value);
 expect(validate(fixture.wire)).toBe(true);
 expect(decodeCapturedMetadataV1(fixture.wire)).toEqual(fixture.value);
 expect(decodeCapturedMetadataV1(fixture.value)).toBe(fixture.value);
 for(const row of [{...fixture.wire,encoding:'bad'}, {...fixture.wire,version:2}, {...fixture.wire,bytes:100663297}, {...fixture.wire,bytes:1}, {...fixture.wire,bytes:33}, {...fixture.wire,data:'!'}, {...fixture.wire,data:'AAAA'}, {...fixture.wire,extra:true}])expect(()=>decodeCapturedMetadataV1(row)).toThrow();
});
