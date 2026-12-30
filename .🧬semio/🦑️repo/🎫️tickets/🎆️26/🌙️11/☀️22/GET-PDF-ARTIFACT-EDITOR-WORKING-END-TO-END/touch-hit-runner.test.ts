import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const modes=["desktop","touch-native","touch-diagnostic"],langs=["en","de"],expected=langs.flatMap(l=>modes.map(m=>l+"-"+m));
test("sealed wrapper invokes each real journey handler in evidence order",()=>{
 const source=readFileSync(join(import.meta.dir,"touch-hit-sealed.ts"),"utf8"),journey=readFileSync(join(import.meta.dir,"touch-hit-journey.ts"),"utf8");
 const match=source.match(/join\(import\.meta\.dir,"touch-hit-journey\.ts"\)((?:,"[^"]+")+)\]/u);
 expect(match).not.toBeNull();const args=[...match![1]!.matchAll(/,"([^"]+)"/gu)].map(v=>v[1]);
 expect(args).toEqual(expected);
 expect(journey).toContain("['en','de'] as const");expect(journey).toContain("['desktop','touch-native','touch-diagnostic'] as const");expect(journey).toContain("handlers[l+'-'+m]");
});
