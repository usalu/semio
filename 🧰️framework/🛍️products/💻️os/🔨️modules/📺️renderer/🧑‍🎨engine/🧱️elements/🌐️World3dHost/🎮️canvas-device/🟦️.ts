import type { Fault } from "@semio-tech/framework";
import { useCallback, useLayoutEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { gpuUnavailableFaultV1 } from "../../🛠️ShellHelpers/🏷️labels/🎮️gpu-unavailable/🟦️.ts";

/** 🎮️ Watches the world canvas for WebGL context loss while the editing scene stays mounted. */
export function useWorldCanvasDeviceV1(hasScene: boolean) {
  const generation = useRef(0);
  const scenePresent = useRef(hasScene);
  const [attempt, setAttempt] = useState(0);
  const [canvas, setCanvas] = useState<HTMLCanvasElement | null>(null);
  const [loss, setLoss] = useState<{ canvas: HTMLCanvasElement; fault: Fault } | null>(null);

  const retry = useCallback(() => {
    setAttempt(++generation.current);
    setCanvas(null);
    setLoss(null);
  }, []);

  const canvasReady = useCallback(({ domElement }: { readonly domElement: HTMLCanvasElement }) => {
    if (!hasScene || !scenePresent.current || attempt !== generation.current) return;
    setCanvas(domElement);
    setLoss(current => current?.canvas === domElement ? current : null);
  }, [hasScene, attempt]);

  useLayoutEffect(() => {
    if (!hasScene && scenePresent.current) retry();
    scenePresent.current = hasScene;
  }, [hasScene, retry]);

  useLayoutEffect(() => {
    if (!hasScene || !canvas) return;
    const lost = (event: Event) => {
      if (attempt !== generation.current) return;
      event.preventDefault();
      const detail = (event as WebGLContextEvent).statusMessage?.trim() || "WebGL context lost.";
      setLoss({ canvas, fault: { ...gpuUnavailableFaultV1(detail), retryable: true } });
    };
    const restored = () => setLoss(current => current?.canvas === canvas ? null : current);
    canvas.addEventListener("webglcontextlost", lost);
    canvas.addEventListener("webglcontextrestored", restored);
    return () => {
      canvas.removeEventListener("webglcontextlost", lost);
      canvas.removeEventListener("webglcontextrestored", restored);
    };
  }, [hasScene, canvas, attempt]);

  return { attempt, canvasReady, fault: hasScene && loss?.canvas === canvas ? loss.fault : null, retry };
}
