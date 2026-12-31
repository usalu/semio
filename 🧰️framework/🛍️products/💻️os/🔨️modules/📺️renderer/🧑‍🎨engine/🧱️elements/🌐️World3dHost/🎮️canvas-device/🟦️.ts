import { watchWorldContext } from "../🌤️view-environment/🟦️.ts";
import type { Fault } from "@semio-tech/framework";
import { useCallback, useLayoutEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { gpuUnavailableFaultV1 } from "../../🛠️ShellHelpers/🏷️labels/🎮️gpu-unavailable/🟦️.ts";

/** 🎮️ Watches the world canvas for WebGL context loss while the editing scene stays mounted. */
export function useWorldCanvasDeviceV1(hasScene: boolean, retireGpu?: () => void) {
  const generation = useRef(0);
  const scenePresent = useRef(hasScene);
  const retired = useRef(new WeakSet<HTMLCanvasElement>());
  const [attempt, setAttempt] = useState(0);
  const [contextGeneration, setContextGeneration] = useState(0);
  const [canvas, setCanvas] = useState<HTMLCanvasElement | null>(null);
  const [loss, setLoss] = useState<{ canvas: HTMLCanvasElement; fault: Fault } | null>(null);

  const retire = useCallback((element: HTMLCanvasElement) => {
    if (retired.current.has(element)) return;
    retired.current.add(element);
    retireGpu?.();
  }, [retireGpu]);

  const retry = useCallback(() => {
    if (canvas) retire(canvas);
    setAttempt(++generation.current);
    setCanvas(null);
    setLoss(null);
  }, [canvas, retire]);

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
    retired.current.delete(canvas);
    const unwatch = watchWorldContext(canvas, (lost, event) => {
      if (attempt !== generation.current) return;
      if (!lost) {
        retired.current.delete(canvas);
        setLoss(current => current?.canvas === canvas ? null : current);
        setContextGeneration(current => current + 1);
        return;
      }
      retire(canvas);
      const detail = (event as WebGLContextEvent).statusMessage?.trim() || "WebGL context lost.";
      setLoss({ canvas, fault: { ...gpuUnavailableFaultV1(detail), retryable: true } });
    });
    return () => { unwatch(); retire(canvas); };
  }, [hasScene, canvas, attempt, retire]);

  return { attempt, canvas, canvasReady, contextGeneration, ready: hasScene && canvas !== null && !loss, fault: hasScene && loss?.canvas === canvas ? loss.fault : null, retry };
}
