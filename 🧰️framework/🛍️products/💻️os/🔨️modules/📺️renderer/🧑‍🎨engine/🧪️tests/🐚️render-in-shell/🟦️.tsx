import React, { type ReactElement, type ReactNode } from "react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { render } from "@semio-tech/ui-react/test";

export function renderInShell(initialLocale: "en" | "de", element: ReactElement) {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale });
  const wrap = (children: ReactNode) => <ShellScopeProvider scope={scope}>{children}</ShellScopeProvider>;
  const view = render(wrap(element));
  return { ...view, rerender: (next: ReactNode) => view.rerender(wrap(next)) };
}
