import { join } from "node:path";

/** 🏠 Selects the same reviewed checkout for packaging, upgrade evidence and promotion. */
export function bimPagesDestinationV1(root: string) {
  return {
    checkout: "/Users/ueli/Documents/bim.semio-tech.com",
    baseline: join(root, "pages-resume-baseline-1231.json"),
    baselinePin: "92db643b435c7863605e409ff810d56bb7b22a3bb77635d63eb4e8d3801823a3",
  };
}
