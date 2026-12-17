from pathlib import Path
import difflib,sys
ticket=Path(sys.argv[1])
renderer=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter")
patch=[]
def edit(p,edits):
 old=p.read_text()
 new=old
 for before, after in edits:
  assert new.count(before)==1,(str(p),before[:170],new.count(before))
  new=new.replace(before,after,1)
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
edit(renderer/"🚚️surface-scene-lanes/🟦️.ts",[
 ('import { WINDOW_RESOURCE } from', 'import { WINDOW_RESOURCE, windowResourceTextDigest } from'),
 ('readonly hash: string; readonly text: string }>();','readonly hash: string; readonly text: string; readonly verified?: boolean }>();'),
 ('function rememberSurfaceSceneLane(key: string, hash: string, text: string): void {','function rememberSurfaceSceneLane(key: string, hash: string, text: string, verified: boolean): void {'),
 ('surfaceSceneLaneCache.set(key, { hash, text });', 'surfaceSceneLaneCache.set(key, { hash, text, verified });'),
 ('  const refByLane = new Map(declared.map((ref) => [ref.lane, ref]));','  const refByLane = new Map(declared.map((ref) => [ref.lane, ref]));\n  const canvasWithRasters = refByLane.has("rasterSources");'),
 ('    if (cached?.hash === ref.hash) {','''    const verify = canvasWithRasters && (lane.lane === "layers" || lane.lane === "rasterSources");
    if (cached?.hash === ref.hash && (!verify || cached.verified)) {'''),
 ('''    if (utf8ByteLength(text) === ref.bytes || (text.length > 0 && lane.optional)) {
      rememberSurfaceSceneLane(cacheKey, ref.hash, text);''','''    const complete = utf8ByteLength(text) === ref.bytes;
    if (verify ? complete && windowResourceTextDigest([text]) === ref.hash : complete || (text.length > 0 && lane.optional)) {
      rememberSurfaceSceneLane(cacheKey, ref.hash, text, verify);'''),
])
edit(renderer/"🧪️tests/🚚️surface-scene-lanes/🟦️.tsx",[
 ('''    it("restores every diagram layer from a payload larger than the surface doc", () => {''','''    it("admits only matching layer and source text for a raster scene", () => {
      const { spine, laneTexts } = canvas2dContract.roundTrip;
      const contents = Object.entries(laneTexts);
      for (const [key, text] of contents.filter(([key]) => key.endsWith(".layers") || key.endsWith(".rasterSources"))) {
        const superseded = text.replace("asset:seal", "asset:dead");
        expect(utf8ByteLength(superseded)).toBe(utf8ByteLength(text));
        for (const authored of [superseded, text.slice(0, -1), text]) {
          surfaceSceneLaneCache.clear();
          const { store, record } = surfaceWithLanes({ ...laneTexts, [key]: authored }, "canvas-2d", canvas2dContract.schema);
          const collected = canvas2dSurfaceLaneTexts(record, store.getState(), spine.lanes);
          expect(collected.get(key)).toBe(authored === text ? text : undefined);
        }
      }
    });

    it("restores every diagram layer from a payload larger than the surface doc", () => {'''),
])
(ticket/"editor-raster-source-authentication.patch").write_text("".join(patch))
print("staged carrier authentication and native fixture consumer")
