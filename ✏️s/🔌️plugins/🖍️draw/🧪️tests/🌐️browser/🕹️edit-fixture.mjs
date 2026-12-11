/** 🧮️ Creates an SVG grid with one independently countable rectangle per layer. */
export function editWorkload({columns,rows},spacing){
 const width=columns*spacing,height=rows*spacing;
 const shapes=Array.from({length:columns*rows},(_,index)=>`<rect x="${index%columns*spacing+3}" y="${Math.floor(index/columns)*spacing+3}" width="18" height="18" fill="#0c4aa4"/>`).join("");
 return {count:columns*rows,width,height,svg:`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">${shapes}</svg>`};
}
