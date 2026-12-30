import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { flushSync } from "react-dom";
import { uiI18nInstance } from "@semio-tech/ui-react/i18n";
import { InkAssetPreview } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧩️ink-preview/🟦️.tsx";
await uiI18nInstance.changeLanguage("en");
function wave(seconds: number) {
  const sampleRate = 8000, bytes = new Uint8Array(44 + seconds * sampleRate * 2), v = new DataView(bytes.buffer);
  for (const [at, text] of [[0,"RIFF"],[8,"WAVE"],[12,"fmt "],[36,"data"]] as const) for (let i=0;i<text.length;i++) bytes[at+i] = text.charCodeAt(i);
  v.setUint32(4, bytes.length - 8, true); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true); v.setUint32(24, sampleRate, true); v.setUint32(28, sampleRate * 2, true); v.setUint16(32, 2, true); v.setUint16(34, 16, true); v.setUint32(40, bytes.length - 44, true);
  let raw = ""; for (const byte of bytes) raw += String.fromCharCode(byte); return btoa(raw);
}
const samples = [wave(4), wave(5)];
function App() {
  const [state, setState] = useState({key:"one", sample:0, serial:0});
  (globalThis as any).setResource = (key: string, sample: number) => flushSync(() => setState(old => ({key, sample, serial:old.serial+1})));
  return <><button onClick={event => { (globalThis as any).playTrusted=event.nativeEvent.isTrusted; const audio = document.querySelector("audio")!; audio.focus(); void audio.play(); }}>Play audio</button><InkAssetPreview node={{type:"media",key:"preview",assetKey:state.key,media:"audio",label:"Silent audio"}} assets={{[state.key]:{mime:"audio/wav",data:samples[state.sample]!}}} /></>;
}
createRoot(document.getElementById("root")!).render(<App />);
