import { useState } from "react";
import { createRoot } from "react-dom/client";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/👤️sample-figure/🔣️.json";
import { ModelPlayground } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🧪️playground/🧊️model/🟦️.tsx";
import { StaffageClock } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/⏱️clock/🧱️core/🟦️.ts";
import { TRACK_DEFAULTS } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/💾️persistence/🟦️.ts";

const asset = fixture.asset as never;
const placement = { ...TRACK_DEFAULTS, id: "one", asset: "sample-figure", xM: 0, zM: 0, yawDeg: 0, mirrored: false, pick: { kind: "pose" as const, pose: "stand" }, offsetS: 0, path: [{ xM: 1, zM: 1 }, { xM: 2, zM: 0 }] };
const assets = new Map([["sample-figure", asset]]);
const clock = new StaffageClock({ fps: 30, durationS: 3, playing: false, reducedMotion: true });
function Probe() {
  const [selected, setSelected] = useState<string | null>("one");
  const [camera, setCamera] = useState<"perspective" | "plan">("perspective");
  return <><button id="select" onClick={() => setSelected(selected === null ? "one" : null)}>Toggle selection</button><button id="camera" onClick={() => setCamera(camera === "plan" ? "perspective" : "plan")}>Toggle camera</button><div style={{ height: "80vh" }}><ModelPlayground placements={[placement]} assets={assets} scale={100} view="light-solid" style="realistic" camera={camera} surface="white" language="en" clock={clock} timelineS={3} selected={selected} onSelect={setSelected} settleMs={0} /></div></>;
}
createRoot(document.getElementById("root")!).render(<Probe />);
