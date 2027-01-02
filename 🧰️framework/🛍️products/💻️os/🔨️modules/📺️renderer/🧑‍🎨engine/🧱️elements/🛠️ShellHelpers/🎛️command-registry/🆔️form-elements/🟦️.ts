/** 🆔️ Element IDs for one staged command form in its owning scope. */
export function commandFormElementIdsV1(addressKey: string): {elementKey: string; executeId: string; argumentPrefix: string} {
  const segments = addressKey.split(":");
  const command = segments.pop() ?? "";
  const owners = segments.map(segment => encodeURIComponent(segment).replaceAll(".", "%2E"));
  const elementKey = [...owners, encodeURIComponent(command)].join(".");
  return {
    elementKey,
    executeId: `command-${elementKey}-execute`,
    argumentPrefix: `command.${elementKey}.arg.`,
  };
}
