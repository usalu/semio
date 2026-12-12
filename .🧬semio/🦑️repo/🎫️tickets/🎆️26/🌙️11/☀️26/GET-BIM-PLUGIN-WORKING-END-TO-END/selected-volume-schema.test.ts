import {expect,test} from 'bun:test';
import Ajv from 'ajv';
import schema from './selected-volume-vectors.schema.json' with {type:'json'};
import vectors from './selected-volume-vectors.json' with {type:'json'};
test('selected volume fixture is closed',()=>{const validate=new Ajv({strict:true,allowUnionTypes:true}).compile(schema);expect(validate(vectors)).toBe(true);expect(validate([{...vectors[0],unexpected:1}])).toBe(false);});
