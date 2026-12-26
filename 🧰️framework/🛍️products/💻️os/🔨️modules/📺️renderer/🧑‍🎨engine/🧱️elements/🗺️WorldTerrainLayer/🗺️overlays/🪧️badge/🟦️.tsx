/** 🪧️ Screen-sized badges and labels standing on the terrain: a pin dot, a lettered disc or a name in a dark pill with a light rim, legible on any terrain colour in light and dark theme. */
import { CanvasTexture, SRGBColorSpace, type ThreeEvent } from "@semio-tech/ui-react";
import { useEffect, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { raycastOnTop } from "./🎯️raycast.ts";

export type TerrainBadgeLook =
  | { readonly kind: "label"; readonly text: string; readonly accent?: string }
  | { readonly kind: "disc"; readonly fill: string; readonly text?: string };

const INK = "#10141a";
const PAPER = "#ffffff";
const FONT = "600 44px system-ui, sans-serif";
const ignoreRaycast = (): void => {};

/** 🖌️ Paints `look` on its own canvas; a size change resets the context, so the font is set after it. */
export function paintTerrainBadge(look: TerrainBadgeLook): { readonly texture: CanvasTexture; readonly aspect: number } {
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d");
  canvas.height = 64;
  if (context) context.font = FONT;
  canvas.width = look.kind === "disc" ? 64 : Math.ceil(context?.measureText(look.text).width ?? 0) + 32;
  if (context) {
    if (look.kind === "disc") {
      for (const [radius, color] of [[31, INK], [27, PAPER], [20, look.fill]] as const) {
        context.beginPath();
        context.arc(32, 32, radius, 0, 2 * Math.PI);
        context.fillStyle = color;
        context.fill();
      }
    } else {
      context.fillStyle = "rgba(16, 20, 26, 0.9)";
      context.fillRect(0, 0, canvas.width, canvas.height);
      context.lineWidth = look.accent ? 10 : 4;
      context.strokeStyle = look.accent ?? PAPER;
      context.strokeRect(0, 0, canvas.width, canvas.height);
    }
    if (look.text) {
      context.font = FONT;
      context.fillStyle = look.kind === "disc" ? INK : PAPER;
      context.textAlign = "center";
      context.textBaseline = "middle";
      context.fillText(look.text, canvas.width / 2, canvas.height / 2 + 2);
    }
  }
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  return { texture, aspect: canvas.width / canvas.height };
}

/** 📌️ One badge of constant screen size, drawn over the surface; `screenHeight` is the sprite's scale without size attenuation. */
export function TerrainBadge({ look, position, screenHeight, center = [0.5, 0.5], name, userData, order = 30, onPointerOver, onPointerOut, onClick, onPointerDown, onPointerMove, onPointerUp }: {
  readonly look: TerrainBadgeLook;
  readonly position: readonly [number, number, number];
  readonly screenHeight: number;
  readonly center?: readonly [number, number];
  readonly name?: string;
  readonly userData?: Record<string, unknown>;
  readonly order?: number;
  readonly onPointerOver?: (event: ThreeEvent<PointerEvent>) => void;
  readonly onPointerOut?: () => void;
  readonly onClick?: (event: ThreeEvent<MouseEvent>) => void;
  readonly onPointerDown?: (event: ThreeEvent<PointerEvent>) => void;
  readonly onPointerMove?: (event: ThreeEvent<PointerEvent>) => void;
  readonly onPointerUp?: (event: ThreeEvent<PointerEvent>) => void;
}) {
  const text = look.text;
  const color = look.kind === "disc" ? look.fill : look.accent;
  const badge = useMemo(() => paintTerrainBadge(look), [look.kind, text, color]);
  useEffect(() => () => badge.texture.dispose(), [badge]);
  const interactive = onPointerOver || onPointerDown;
  return (
    <sprite name={name} userData={userData} position={[...position]} center={[...center]} scale={[screenHeight * badge.aspect, screenHeight, 1]} renderOrder={order} raycast={interactive ? raycastOnTop : ignoreRaycast} onPointerOver={onPointerOver} onPointerOut={onPointerOut} onClick={onClick} onPointerDown={onPointerDown} onPointerMove={onPointerMove} onPointerUp={onPointerUp}>
      <spriteMaterial map={badge.texture} sizeAttenuation={false} depthTest={false} depthWrite={false} toneMapped={false} />
    </sprite>
  );
}
