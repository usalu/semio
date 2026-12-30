import type { Page } from "playwright";
import type { OpenedUiV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";
import { openedInputCandidateV1 } from "./ifc-opened-input-candidate";

/** 🧭 Proposed browser-neutral port extension; witness and artifact authority are unchanged. */
export interface OpenedInputUiProposalV1 extends OpenedUiV1 {
  fill(selector: string, value: string): Promise<void>;
  inputValue(selector: string): Promise<string>;
  blur(selector: string): Promise<void>;
}

/** 🪟 Ticket-only registration through the existing actual page owner. */
export function openedInputOwnerProposalV1(page: Page, signal: AbortSignal): { ui: OpenedInputUiProposalV1; finish(): Promise<void> } {
  const owner = openedInputCandidateV1(page, signal);
  const ui: OpenedInputUiProposalV1 = { ...owner.ui, fill: owner.fill, inputValue: owner.inputValue, blur: owner.blur };
  return { ui, finish: () => owner.finish() };
}
