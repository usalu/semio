/** 🪢️ The graph endpoint and position of a dropped wire. */
export type WireDrop = {
  readonly node: string;
  readonly port: string;
  readonly direction: "input" | "output";
  readonly x: number;
  readonly y: number;
  readonly screenX: number;
  readonly screenY: number;
  readonly valueTypes: readonly string[];
};
