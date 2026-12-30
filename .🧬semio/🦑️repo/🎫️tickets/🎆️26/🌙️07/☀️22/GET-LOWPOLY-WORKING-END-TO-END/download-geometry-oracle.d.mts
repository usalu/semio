type Format = "obj" | "ply" | "stl";

type GeometryProof = {
  scope: "explicit-file-geometry";
  file: string;
  format: Format;
  expect: string;
  sha256: string;
  bytes: number;
  corners: number;
  triangleCount: number;
  area: number;
  attributesChecked: string[];
  windingChecked: boolean;
};

export function verifyExport(input: { file: string; format: Format; expect: string }): GeometryProof;
export function runCli(args: string[]): GeometryProof;
