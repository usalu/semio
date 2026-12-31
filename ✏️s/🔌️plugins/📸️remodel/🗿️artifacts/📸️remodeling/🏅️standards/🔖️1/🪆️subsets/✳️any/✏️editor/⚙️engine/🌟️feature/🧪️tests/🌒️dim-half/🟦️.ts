/** 🌒️ The premise of the dim-half fixture, computed with mathjs: at the usual FAST threshold the dim half has no corner, at the faint one every grid cell has some. */
import { expect, test } from "bun:test";
import { matrix, type Matrix } from "mathjs";
import law from "../🧫️fixtures/🌒️dim-half.json";

const inside = (value: number) => value % law.step >= law.offset && value % law.step < law.offset + law.square;
const image: Matrix = matrix(Array.from({ length: law.height }, (_, y) => Array.from({ length: law.width }, (_, x) => law.background + (inside(x) && inside(y) ? (x < law.width / 2 ? law.bright : law.dim) : 0))));
const circle = [[0, -3], [1, -3], [2, -2], [3, -1], [3, 0], [3, 1], [2, 2], [1, 3], [0, 3], [-1, 3], [-2, 2], [-3, 1], [-3, 0], [-3, -1], [-2, -2], [-1, -3]];

function corner(x: number, y: number, threshold: number) {
  const centre = image.get([y, x]) as number;
  const signs = circle.map(([dx, dy]) => {
    const value = image.get([y + dy, x + dx]) as number;
    return value > centre + threshold ? 1 : value < centre - threshold ? -1 : 0;
  });
  return signs.some((sign, start) => sign !== 0 && Array.from({ length: 9 }, (_, k) => signs[(start + k) % 16]).every((other) => other === sign));
}

function cellsWithCorners(threshold: number) {
  const cells = new Set<string>();
  for (let y = 3; y < law.height - 3; y++) for (let x = 3; x < law.width - 3; x++) if (corner(x, y, threshold)) cells.add(`${Math.floor(x / law.cell)},${Math.floor(y / law.cell)}`);
  return [...cells].filter((cell) => Number(cell.split(",")[0]) * law.cell >= law.width / 2).length;
}

test("only the faint threshold reaches the dim half, and it reaches every cell of it", () => {
  expect(cellsWithCorners(law.strongThreshold)).toBe(0);
  expect(cellsWithCorners(law.faintThreshold)).toBe((law.width / 2 / law.cell) * (law.height / law.cell));
});
