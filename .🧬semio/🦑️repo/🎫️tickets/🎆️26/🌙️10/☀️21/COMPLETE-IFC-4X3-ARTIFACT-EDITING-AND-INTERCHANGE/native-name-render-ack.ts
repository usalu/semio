type Publication = "none" | "captured" | "admitted" | "presented" | "acknowledged" | "transferred";

const advance: Readonly<Record<string, readonly [Publication, Publication]>> = {
  admit: ["captured", "admitted"],
  present: ["admitted", "presented"],
  ack: ["presented", "acknowledged"],
};

export function admitStagedSelection(actions: readonly string[]): boolean {
  let publication: Publication = "none";
  let accepted = false;
  for (const action of actions) {
    switch (action) {
      case "capture":
        publication = "captured";
        break;
      case "replace":
      case "close":
      case "away":
      case "back":
        publication = "none";
        break;
      case "take":
        accepted = publication === "acknowledged";
        if (accepted) publication = "transferred";
        break;
      case "foreignTake":
        accepted = false;
        break;
      default: {
        const transition = advance[action];
        if (transition?.[0] === publication) publication = transition[1];
      }
    }
  }
  return accepted;
}
