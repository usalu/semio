from pathlib import Path
import sqlite3
import sys

ticket = Path(__file__).parent
records = [line.split("\t") for line in (ticket/"din4108-model-drying-plane.tsv").read_text().splitlines()]
query = """
WITH current AS (
  SELECT i,saturation-pressure AS gap FROM profile
  WHERE i >= ? AND i < ?
), ranked AS (
  SELECT i,RANK() OVER(ORDER BY gap) AS rank FROM current
)
SELECT CASE WHEN count(*)=1 THEN min(i) END
FROM ranked WHERE rank=1
"""
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE profile(i INTEGER PRIMARY KEY,sd REAL,pressure REAL,saturation REAL)")
    for name, first, wet, sd, pressure, sat, expected in records:
        first=int(first)
        columns=[tuple(map(float, c.split(","))) for c in (sd,pressure,sat)]
        size=len(columns[0])
        selected=None
        if wet=="0" and 1 <= first < size-1 and all(len(c)==size for c in columns):
            db.execute("DELETE FROM profile")
            db.executemany("INSERT INTO profile VALUES(?,?,?,?)",[(i,*row) for i,row in enumerate(zip(*columns))])
            rows=db.execute("""
            WITH ordered AS (
              SELECT *, lag(sd) OVER(ORDER BY i) AS previous FROM profile
            )
            SELECT count(*) FROM ordered
            WHERE (i=0 AND sd<>0) OR (i>0 AND (sd IS NULL OR sd<=previous)) OR
              (i>=? AND i<? AND (pressure IS NULL OR saturation IS NULL OR pressure<0 OR saturation<pressure))
            """,(first,size-1)).fetchone()[0]
            if rows==0:
                selected=db.execute(query,(first,size-1)).fetchone()[0]
        assert ("-" if selected is None else str(selected))==expected,(name,selected,expected)
print("independent SQLite pressure selection",len(records),"cases")
if len(sys.argv)==3:
    source=Path(sys.argv[1]).read_text()
    def definition(signature):
        start=source.index(signature)
        depth=0
        body=source.index("{",start)
        for i, character in enumerate(source[body:],body):
            depth += (character == "{") - (character == "}")
            if depth == 0:
                return source[start:i+1]
        raise ValueError(signature)
    constants = [line for line in source.splitlines() if line.startswith(("pub const ANNEX_A_SUMMER_BOUNDARY_PA", "pub const ANNEX_A_PERIOD_SECONDS"))]
    delta = next(line for line in Path(sys.argv[2]).read_text().splitlines() if line.startswith("pub const DELTA_0_KG_M_S_PA"))
    helpers="\n".join([delta, *constants, *(definition(signature) for signature in (
        "pub enum AnnexADryingExposure", "impl AnnexADryingExposure",
        "fn least_cold_side_pressure_gap_pa", "fn model_drying_reserve",
    ))])
    runner=r'''
struct VapourProfile { sd_m: Vec<f64>, p_pa: Vec<f64>, p_sat_pa: Vec<f64>, planes: Vec<usize> }
fn values(raw: &str) -> Vec<f64> { raw.split(',').map(|cell| cell.parse().unwrap()).collect() }
fn main() {
    let source=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut count=0;
    for line in source.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let profile=VapourProfile { sd_m: values(fields[3]), p_pa: values(fields[4]), p_sat_pa: values(fields[5]), planes: if fields[2]=="0" {vec![]} else {vec![1]} };
        let actual=least_cold_side_pressure_gap_pa(&profile,fields[1].parse().unwrap()).map(|(index,_)| index.to_string()).unwrap_or_else(|| "-".into());
        assert_eq!(actual,fields[6],"{}",fields[0]);
        for (exposure, factor) in [
            (AnnexADryingExposure::WallOrAtticCeiling, 500.0),
            (AnnexADryingExposure::ShadedOrLightRoof, 500.0),
            (AnnexADryingExposure::UnshadedDarkRoof, 800.0),
        ] {
            let reserve=model_drying_reserve(&profile,fields[1].parse().unwrap(),exposure);
            if let Ok(index)=fields[6].parse::<usize>() {
                let (selected,gap,capacity)=reserve.expect(fields[0]);
                assert_eq!(selected,index);
                assert_eq!(gap,profile.p_sat_pa[index]-profile.p_pa[index]);
                let inside=profile.sd_m[index];
                let outside=profile.sd_m.last().unwrap()-inside;
                let expected=0.0000000002 * factor * 7_776_000.0 * (inside.recip()+outside.recip());
                assert!((capacity-expected).abs()<1e-10,"{}",fields[0]);
            } else {
                assert!(reserve.is_none(),"{}",fields[0]);
            }
        }
        count+=1;
    }
    println!("actual Rust pressure selection and evaporation {count} cases across three exposures");
}
'''
    out=ticket/"🗑️generated"
    out.mkdir(exist_ok=True)
    (out/"din4108-model-drying-plane.rs").write_text(runner+"\n"+helpers+"\n")
