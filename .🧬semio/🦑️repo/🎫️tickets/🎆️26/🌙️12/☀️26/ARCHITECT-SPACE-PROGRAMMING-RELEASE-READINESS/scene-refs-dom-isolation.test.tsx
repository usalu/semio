import { render } from "@testing-library/react";
import { expect, it, vi } from "vitest";
it("preserves ordinary svg references and events outside World3d", () => { const ref = vi.fn(), click = vi.fn(); const view = render(<svg><g ref={ref}><line onClick={click} /><text>Label</text></g></svg>); expect(ref.mock.calls.at(-1)?.[0]).toBeInstanceOf(SVGElement); view.container.querySelector("line")!.dispatchEvent(new MouseEvent("click", { bubbles: true })); expect(click).toHaveBeenCalledOnce(); view.unmount(); });
