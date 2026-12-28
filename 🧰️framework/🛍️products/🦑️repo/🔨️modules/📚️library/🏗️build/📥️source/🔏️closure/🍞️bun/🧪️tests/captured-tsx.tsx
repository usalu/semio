/** @jsxRuntime classic */
/** @jsx h */
import { result as jsx } from "./captured-jsx.jsx";
import expected from "./captured-reactive.json" with { type: "json" };

const h = (tag: string, props: { id: string }, ...children: string[]) => ({ tag, id: props.id, children });
const text: string = "ready";
export const result = <span id="typescript">{text}</span>;

/** 🔎️ Confirms that the captured loader preserves TypeScript and JavaScript JSX values. */
export function runCapturedBuildSourceV1() {
  if (JSON.stringify([result, { tag: jsx.type, id: jsx.props.id, children: [jsx.props.children] }]) !== JSON.stringify(expected)) throw new Error("Captured JSX changed presentation");
}
