const fs = require("node:fs");
const path = require("node:path");
const {spawnSync} = require("node:child_process");
const law=JSON.parse(fs.readFileSync(path.join(__dirname,"sparse-thumbnail.json"),"utf8"));
const generated=path.join(__dirname,"🗑️generated"), binary=path.join(generated,"sparse-thumbnail-harness");
let checks=0;
for (const test of law.cases){
 const pixels=Buffer.alloc(test.width*test.height*4);if(test.fill)for(let at=0;at<pixels.length;at+=4)Buffer.from(test.fill).copy(pixels,at);for(const point of test.pixels||[])Buffer.from(point.rgba).copy(pixels,(point.y*test.width+point.x)*4);
 const input=path.join(generated,"sparse-thumbnail-input.rgba");fs.writeFileSync(input,pixels);let previous;
 for(const budget of law.budgets){const run=spawnSync(binary,[input,String(test.width),String(test.height),String(budget)],{encoding:"utf8"});if(run.status!==0)throw Error(test.id+" budget "+budget+": "+run.stderr);const output=JSON.parse(run.stdout);if(previous&&JSON.stringify(previous)!==JSON.stringify(output.cells))throw Error(test.id+" changed with the work budget");previous=output.cells;
  for(const cell of test.cells){const actual=output.cells[cell.y*law.side+cell.x];if(JSON.stringify(actual)!==JSON.stringify(cell.rgba))throw Error(test.id+" colour mismatch: "+actual);checks++;}
  for(const [x,y] of test.empty){if(output.cells[y*law.side+x][3]!==0)throw Error(test.id+" unexpected occupied cell");checks++;}
  const occupied=output.cells.filter(cell=>cell[3]!==0).length;if(occupied!==(test.fill?law.side*law.side:test.cells.length))throw Error(test.id+" occupied cell count: "+occupied);
 }
}
process.stdout.write(checks+" sparse draft fixture checks passed across 3 budgets\n");
