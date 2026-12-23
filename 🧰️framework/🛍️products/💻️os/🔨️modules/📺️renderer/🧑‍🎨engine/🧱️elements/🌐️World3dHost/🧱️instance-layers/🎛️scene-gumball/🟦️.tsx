/** 🎛️ World3d instance layers, scene gumball: the transform gumball a selection carries in the three.js scene. */
import { useEffect, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { UnifiedGumball, useUiDriver, type GumballConfig, type GumballHandleKind, type GumballPose, type UnifiedGumballProps, Object3D } from "@semio-tech/ui-react";
import { useUiCanvasHovered } from "../../🧮️gumball-math/🟦️.ts";
import { WORLD_GUMBALL_UNLOCKED, worldGumballConstrainPoseV1, worldGumballLockKeyV1, type WorldGumballLockV1, type WorldGumballReadoutStateV1 } from "../../🔐️gumball-lock/🟦️.ts";

//#region 🔖️World3dHost
//#region WorldSceneParsing
export function SceneGumball({
  target,
  frame,
  onReadout,
  config,
  active,
  onDraggingChanged,
  onHandleHit,
  onDragStart,
  onDrag,
  onDragEnd,
  onDragCancel,
}: {
  readonly target?: readonly [number, number, number];
  /** 🧭️ The orientation of the gumball axes (a unit quaternion), the world axes when absent. */
  readonly frame?: readonly [number, number, number, number];
  readonly onReadout?: (state: WorldGumballReadoutStateV1 | null) => void;
  readonly config: GumballConfig;
  readonly active: boolean;
  readonly onDraggingChanged: (dragging: boolean) => void;
  readonly onHandleHit?: (kind: GumballHandleKind | null) => void;
  readonly onDragStart?: (kind: GumballHandleKind, before: GumballPose) => void;
  readonly onDrag?: (kind: GumballHandleKind, pose: GumballPose) => void;
  readonly onDragEnd: (kind: GumballHandleKind, before: GumballPose, after: GumballPose) => void;
  readonly onDragCancel: UnifiedGumballProps["onDragCancel"];
}) {
  const pivotRef = useRef<Object3D>(new Object3D());
  const draggingRef = useRef(false);
  const [ready, setReady] = useState(false);
  const driver = useUiDriver();
  const hovered = useUiCanvasHovered(driver.gumball === "hover");
  const lockRef = useRef<WorldGumballLockV1>(WORLD_GUMBALL_UNLOCKED);
  const modifier = useMemo(() => ({
    key: (key: string, shiftKey: boolean): boolean => {
      const next = worldGumballLockKeyV1(lockRef.current, key, shiftKey);
      if (next) lockRef.current = next;
      return next !== null;
    },
    constrain: (kind: GumballHandleKind, before: GumballPose, after: GumballPose): GumballPose => {
      const { pose, motion } = worldGumballConstrainPoseV1(lockRef.current, kind, before, after);
      onReadout?.({ lock: lockRef.current, motion, frame: before.quaternion });
      return pose as GumballPose;
    },
  }), [onReadout]);
  const [qx, qy, qz, qw] = frame ?? [0, 0, 0, 1];
  useEffect(() => {
    if (!target || draggingRef.current) return;
    pivotRef.current.position.set(target[0], target[1], target[2]);
    pivotRef.current.quaternion.set(qx, qy, qz, qw);
    pivotRef.current.scale.set(1, 1, 1);
    pivotRef.current.updateMatrixWorld(true);
    setReady(true);
  }, [target, qx, qy, qz, qw]);
  if (!active || !target || !ready || (!hovered && !draggingRef.current)) return null;
  return (
    <>
      <primitive object={pivotRef.current} />
      <UnifiedGumball
        target={pivotRef.current}
        config={config}
        onHandleHit={onHandleHit}
        onDraggingChanged={(dragging) => {
          draggingRef.current = dragging;
          lockRef.current = WORLD_GUMBALL_UNLOCKED;
          if (!dragging) onReadout?.(null);
          onDraggingChanged(dragging);
        }}
        onDragStart={onDragStart}
        onDrag={onDrag}
        onDragCancel={onDragCancel}
        modifier={modifier}
        onDragEnd={(kind, before, after) => {
          onDragEnd(kind, before, after);
          pivotRef.current.position.set(after.position[0], after.position[1], after.position[2]);
          pivotRef.current.quaternion.set(after.quaternion[0], after.quaternion[1], after.quaternion[2], after.quaternion[3]);
          pivotRef.current.scale.set(after.scale[0], after.scale[1], after.scale[2]);
          pivotRef.current.updateMatrixWorld(true);
          draggingRef.current = false;
        }}
      />
    </>
  );
}
//#endregion WorldSceneParsing
//#endregion 🔖️World3dHost
