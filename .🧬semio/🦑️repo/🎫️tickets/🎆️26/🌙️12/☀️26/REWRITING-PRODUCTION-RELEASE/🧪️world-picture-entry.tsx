import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { World3dHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx";

function App() {
  const [picture, setPicture] = useState<undefined | { id: number; width: number; height: number; transparent: boolean; filename: string }>();
  const scene = {
    cameraJson: JSON.stringify({ position:[4,-6,4],target:[0,0,0],up:[0,0,1],fov:45 }),
    meshesJson: JSON.stringify([{id:"cube",kind:"box"}]),
    instancesJson: JSON.stringify([{id:"cube-1",meshId:"cube",position:[0,0,0]}]),
    selectionJson: "{}", interactionJson: '{"activeUtility":"select"}',
    environmentJson: JSON.stringify({background:"#ffffff",toneMapping:"aces",exposure:2,pictureRequest:picture}),
  };
  return <div><button id="opaque" onClick={() => setPicture({id:1,width:640,height:480,transparent:false,filename:"world-opaque"})}>Opaque</button><button id="transparent" onClick={() => setPicture({id:2,width:128,height:96,transparent:true,filename:"world-transparent"})}>Transparent</button><div style={{width:640,height:480}}><World3dHost node={{type:"componentScene",surfaceId:"picture-proof",controllerId:"picture-proof",componentKind:"world-3d",world3d:scene}} onAction={() => {}} /></div></div>;
}
createRoot(document.getElementById("root")!).render(<App />);
