// #region 🔌️Adapters

import { cleanup } from "@testing-library/react";
import { afterEach, describe } from "vitest";
import { registerOwnsUncontrolledStateExactTests } from "./🔶️owns-uncontrolled-state-exact/🟦️.tsx";
import { registerDismissesNestedSiblingDialogsTests } from "./🔸️dismisses-nested-sibling-dialogs/🟦️.tsx";
import { registerSharedBorderPaddingTests } from "./🔹️shared-border-padding/🟦️.tsx";
import { registerInheritsOneScopedIsolationTests } from "./🟠️inherits-one-scoped-isolation/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 💬️DialogMatrix
describe("Dialog", () => {
  afterEach(cleanup);
  registerOwnsUncontrolledStateExactTests();
  registerDismissesNestedSiblingDialogsTests();
  registerInheritsOneScopedIsolationTests();
  registerSharedBorderPaddingTests();
});
// #endregion 💬️DialogMatrix
