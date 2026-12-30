import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {csvParse} from 'd3-dsv';
import {simulate,OCTAVE_BANDS} from './engine.mjs';
import {arrivalCsv} from './arrivals.mjs';

test('arrival CSV matches the shared fixture and preserves ordered paths and bands',()=>{
 const fixture=JSON.parse(readFileSync(new URL('./scene.fixture.json',import.meta.url)));
 const pair=simulate(fixture.scene).pairs[0],rows=csvParse(arrivalCsv(pair,OCTAVE_BANDS));
 assert.equal(rows.length,1+pair.reflections.length);
 assert.equal(rows[0].path,'direct');
 assert.equal(Number(rows[0]['distance (m)']),fixture.expected.directDistance);
 assert.equal(Number(rows[0]['arrival time (ms)']),pair.direct.delay*1000);
 assert.equal(Number(rows[0]['energy 1000 Hz (relative)']),pair.direct.bands[3]);
 const index=pair.reflections.findIndex(p=>p.boundaries.length===2);
 assert.ok(index>=0);
 assert.equal(rows[index+1]['ordered surfaces'],pair.reflections[index].boundaries.join(' > '));
 assert.equal(Number(rows[index+1]['relative energy']),pair.reflections[index].energy);
 const hostile={...pair,sourceId:'=x,"y"',receiverId:'-r'};
 const escaped=csvParse(arrivalCsv(hostile,OCTAVE_BANDS));
 assert.equal(escaped[0].source, "\u0027=x,\"y\"");
 assert.equal(escaped[0].listener,"'-r");
});
