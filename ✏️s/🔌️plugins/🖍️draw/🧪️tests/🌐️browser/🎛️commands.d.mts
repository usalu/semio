interface CommandRequest {
  prefix: string;
  category: string;
  command: string;
  panelLabel: Readonly<Record<string, string>>;
}

interface CommandLocator {
  first(): CommandLocator;
  isVisible(): Promise<boolean>;
  getAttribute(name: string, options?: { timeout?: number }): Promise<string | null>;
  click(options?: { timeout?: number }): Promise<void>;
  waitFor(options: { state: "visible"; timeout: number }): Promise<void>;
}

interface CommandPage {
  locator(selector: string): CommandLocator;
  getByRole(role: "button", options: { name: RegExp }): CommandLocator;
}

export function openCommandRow(page: CommandPage, request: CommandRequest, timeout?: number): Promise<CommandLocator>;
export function openCommandForm(
  page: CommandPage,
  request: CommandRequest,
  timeout?: number,
): Promise<{ execute: CommandLocator; arg(name: string): CommandLocator }>;
