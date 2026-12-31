import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import * as React from "../../../⚛️react-port/🟦️.ts";
import {World3dPictureContext} from "../../../🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts";
import type {createWorldPictureOwnerV1} from "./world-picture-owner.ts";

/** 🖼️ Mounts the owner inside the shell, so its temporary picture inherits the real renderer context. */
export function WorldPictureHostV1({owner,locale,terminology}:{owner:ReturnType<typeof createWorldPictureOwnerV1>;locale:string;terminology:string}):React.ReactElement|null {
  const job = React.useSyncExternalStore(owner.subscribe,owner.snapshot,owner.snapshot);
  React.useEffect(() => owner.mount(locale,terminology),[owner,locale,terminology]);
  const [PictureWindow,setPictureWindow] = React.useState<typeof import("../../../🌐️World3dHost/🖼️picture/🪟️read-only/🟦️.tsx").World3dPictureWindowV1 | null>(null);
  React.useEffect(() => {if (!job || PictureWindow) return;let current = true;void import("../../../🌐️World3dHost/🖼️picture/🪟️read-only/🟦️.tsx").then(module => {if (current) setPictureWindow(() => module.World3dPictureWindowV1);},() => {});return () => {current = false;};},[job,PictureWindow]);
  if (!job || !PictureWindow) return null;
  return <div aria-hidden="true" inert style={{position:"fixed",left:-10000,top:0,width:schema.definitions.WorldPolicy.const.edge,height:schema.definitions.WorldPolicy.const.edge,overflow:"hidden",pointerEvents:"none"}}>
    <World3dPictureContext.Provider value={owner.registry}>
      <PictureWindow key={`${job.documentId}/${job.windowId}`} documentId={job.documentId} windowId={job.windowId} surfaceId={job.windowId} controllerId={job.windowId} scene={job.scene} />
    </World3dPictureContext.Provider>
  </div>;
}
