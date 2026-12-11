import { test,expect } from 'bun:test';
import fixture from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-renderer-async-boundary/🛰️text-stream-maintenance-queue-and-presenter-retirement/🧫️fixtures/🔣️.json';
test('stream ownership follows exact lifetime equality',()=>{for(const row of fixture.cases)expect(row.from===row.to).toBe(row.accept)});
