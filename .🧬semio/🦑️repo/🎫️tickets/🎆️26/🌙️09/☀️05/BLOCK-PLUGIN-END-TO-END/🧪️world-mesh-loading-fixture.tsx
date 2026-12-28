import React, { useState, use } from "react";
import { useLoader } from "@react-three/fiber";
import { Loader } from "three";
import { createRoot } from "react-dom/client";
import { createWorldMeshLoading } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/🟦️.ts";
import { WorldMeshLoadingContext, WorldMeshLoadingPane, WorldMeshAsset } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/🟦️.tsx";

import { worldMeshProgressEvents, type WorldMeshProgress, type WorldMeshDownload } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/📏️progress/🟦️.ts";

const readings = new Map<string, WorldMeshDownload>();
const progress: WorldMeshProgress = { ...worldMeshProgressEvents, active(url) {
 const reading = readings.get(url);
 return reading && [reading];
} };
Object.assign(window, { reportMeshBytes: (url: string, read: number, total: number) => {
 readings.set(url, { key: url, read, total });
 worldMeshProgressEvents.update();
} });

const forest = Promise.withResolvers<string>();
let stone = Promise.withResolvers<string>();
let invalidations = 0;
class StoneLoader extends Loader<string> {
 load(_url: string, resolve: (value: string) => void, _progress?: (event: ProgressEvent) => void, reject?: (error: unknown) => void) {
  void stone.promise.then(resolve, reject);
 }
}
const resetStone = (url: string) => {
 invalidations++;
 stone = Promise.withResolvers<string>();
 useLoader.clear(StoneLoader, url);
};
Object.assign(window, { meshCacheInvalidations: () => invalidations });
const keepCache = () => {};
let activeForestConsumers = 0;
const retainForest = () => {
 activeForestConsumers++;
 return () => { activeForestConsumers--; };
};
const canCancelForest = (url: string) => url === "forest";
Object.assign(window, { activeForestConsumers: () => activeForestConsumers });

const replacement = Promise.resolve("Replacement loaded");

function Pending({ request }: { request: Promise<string> }) {
 return <span>{use(request)}</span>;
}

function CurrentStone() { return <span>{useLoader(StoneLoader, "stone")}</span>; }

function World({ id, locale, includeStone }: { id: string; locale: string; includeStone?: boolean }) {
 const [loading] = useState(createWorldMeshLoading);
 const [replace, setReplace] = useState(false);
 return <section id={id}>
  <WorldMeshLoadingPane loading={loading} progress={progress} locale={locale} glassClass="" />
  <WorldMeshLoadingContext.Provider value={loading}>
   <WorldMeshAsset url="forest" resetCache={keepCache} retainSource={retainForest} canCancelSource={canCancelForest}><Pending request={forest.promise} /></WorldMeshAsset>
   <WorldMeshAsset url="forest" resetCache={keepCache} retainSource={retainForest} canCancelSource={canCancelForest}><Pending request={forest.promise} /></WorldMeshAsset>
   {includeStone && [0, 1].map(id => <WorldMeshAsset key={id} url={replace ? "replacement" : "stone"} resetCache={resetStone}>
    {replace ? <Pending request={replacement} /> : <CurrentStone />}
   </WorldMeshAsset>)}
  </WorldMeshLoadingContext.Provider>
  {id === "first" && <button onClick={() => forest.resolve("Forest loaded")}>Finish forest</button>}
  {id === "second" && <>
   <button onClick={() => stone.reject(new Error("Fixture fetch failed"))}>Fail stone</button>
   <button onClick={() => stone.resolve("Stone loaded")}>Finish stone</button>
   <button onClick={() => setReplace(true)}>Replace stone</button>
  </>}
 </section>;
}
createRoot(document.querySelector("main")!).render(<><World id="first" locale="en-US" /><World id="second" locale="de-DE" includeStone /></>);
