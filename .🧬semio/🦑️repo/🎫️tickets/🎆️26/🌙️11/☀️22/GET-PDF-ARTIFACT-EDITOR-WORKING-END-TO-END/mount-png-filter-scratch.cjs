const fs=require("node:fs");
const path=require("node:path");
const [pixels]=process.argv.slice(2);
const filters=path.join(pixels,"🧮️png-filters-and-samples/🦀️.rs");
const encoding=path.join(pixels,"📤️png-encoding-core/🦀️.rs");
const oldFilters=fs.readFileSync(filters,"utf8");
const oldEncoding=fs.readFileSync(encoding,"utf8");
const find=(name,text)=>text.match(new RegExp("^(?:pub\\(super\\) )?fn "+name+"\\([\\s\\S]+?\\n\\}","m"))?.[0];
const oldRow=find("filter_row",oldFilters),oldChoose=find("choose_filter",oldFilters),oldPack=find("pack_idat",oldEncoding);
if(!oldRow?.includes("let mut out = vec!") || !oldChoose?.includes("let mut best = Vec::new()") || !oldPack?.includes("prev = Some(row.to_vec())"))throw Error("PNG filter source changed");
const row=`fn filter_row(filter_type: u8, cur: &[u8], prev: Option<&[u8]>, bpp: usize, out: &mut [u8]) -> i64 {
    let mut sum = 0;
    for (x, byte) in out.iter_mut().enumerate() {
        let a = if x >= bpp { cur[x - bpp] } else { 0 };
        let b = prev.map_or(0, |p| p[x]);
        let c = if x >= bpp { prev.map_or(0, |p| p[x - bpp]) } else { 0 };
        *byte = match filter_type {
            1 => cur[x].wrapping_sub(a),
            2 => cur[x].wrapping_sub(b),
            3 => cur[x].wrapping_sub(((a as u16 + b as u16) / 2) as u8),
            4 => cur[x].wrapping_sub(paeth(a, b, c)),
            _ => unreachable!("caller only passes 1..=4"),
        };
        sum += i64::from((*byte as i8).unsigned_abs());
    }
    sum
}`;
const choose=`pub(super) fn choose_filter(cur: &[u8], prev: Option<&[u8]>, bpp: usize, best: &mut [u8], scratch: &mut [u8]) -> u8 {
    let mut best_ft = 0;
    let mut best_sum: i64 = cur.iter().map(|&byte| i64::from((byte as i8).unsigned_abs())).sum();
    best.copy_from_slice(cur);
    for ft in 1..=4 {
        let sum = filter_row(ft, cur, prev, bpp, scratch);
        if sum < best_sum {
            best_sum = sum;
            best_ft = ft;
            best.copy_from_slice(scratch);
        }
    }
    best_ft
}`;
const pack=`fn pack_idat(width: u32, height: u32, _color_type: u8, _bit_depth: u8, packed: &[u8], bpp: usize) -> Vec<u8> {
    if height == 0 { return Vec::new(); }
    let row_bytes = width as usize * bpp;
    let mut idat = Vec::with_capacity((row_bytes + 1) * height as usize);
    let mut scratch = vec![0; row_bytes];
    let mut prev = None;
    for y in 0..height as usize {
        let row = &packed[y * row_bytes..(y + 1) * row_bytes];
        let at = idat.len();
        idat.resize(at + 1 + row_bytes, 0);
        let (kind, filtered) = idat[at..].split_first_mut().expect("filter byte");
        *kind = choose_filter(row, prev, bpp, filtered, &mut scratch);
        prev = Some(row);
    }
    idat
}`;
fs.writeFileSync(filters,oldFilters.replace(oldRow,row).replace(oldChoose,choose));
fs.writeFileSync(encoding,oldEncoding.replace(oldPack,pack));
