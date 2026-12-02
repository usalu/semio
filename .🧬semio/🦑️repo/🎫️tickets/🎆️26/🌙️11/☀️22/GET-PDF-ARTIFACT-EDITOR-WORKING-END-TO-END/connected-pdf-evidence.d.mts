export const CONNECTED_TEXT: string;
export const CONNECTED_AGENT_TEXT: string;
export const CONNECTED_FILE: string;
export const CONNECTED_AGENT_FILE: string;
export function connectedPdfVerdicts(
  report: unknown,
  product: Readonly<Record<string, string>>,
  exportVerified: boolean,
  agentExportVerified: boolean,
): { suite: "connected"; step: string; pass: boolean }[];
