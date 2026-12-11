import { test,expect } from 'bun:test';
import fixture from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-renderer-async-boundary/🛰️text-stream-maintenance-queue-and-presenter-retirement/🧫️fixtures/🈶️ime.json';
test('IME ownership follows the documented host sequence',()=>{for(const row of fixture.cases){let owner:number|null|undefined=row.browser?row.start:undefined;for(const update of row.updates)if(update.text&&owner===undefined)owner=update.owner;expect(owner===undefined||owner===row.commit).toBe(row.accept)}});
