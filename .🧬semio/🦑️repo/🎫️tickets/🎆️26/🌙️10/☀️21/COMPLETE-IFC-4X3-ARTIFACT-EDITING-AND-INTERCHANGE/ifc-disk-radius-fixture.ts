/** 🧪 Derive a direct private straight swept disk from the retained official CSG fixture. */
import { sweptDiskFixture } from "./ifc-straight-swept-disk-fixture.ts";
export function diskRadiusFixture(hollow = false) {
  return sweptDiskFixture(hollow).replace(/^#400[0-3]=.*\n/gmu, "");
}
