const bounds = [0, 0, 10, 0];
const width = 100, height = 100;
const span = [Math.max(bounds[2]-bounds[0], 1e-9), Math.max(bounds[3]-bounds[1], 1e-9)];
const scale = Math.min(width * .96/span[0], height * .96/span[1]);
const offset = [(width-span[0]*scale)/2, (height-span[1]*scale)/2];
const project = p => [offset[0]+(p[0]-bounds[0])*scale, height-offset[1]-(p[1]-bounds[1])*scale];
const result = [project([0,0]), project([10,0])];
if (Math.abs(result[0][0]-2)>1e-8 || Math.abs(result[1][0]-98)>1e-8 || Math.abs(result[0][1]-50)>1e-7) throw Error("bad projection");
console.log(result);
