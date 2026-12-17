//! 🧱️ Bounded IFC4 receipt for one selected static root primitive.
use std::fmt::{self, Write};

pub const MAX_RECEIPT_BYTES: usize = 2048;

pub enum ReceiptPrimitive {
    Box([f64; 3]),
    Cylinder { radius: f64, height: f64 },
    Sphere { radius: f64 },
}

impl ReceiptPrimitive {
    pub fn is_valid(&self) -> bool {
        let positive = |value: &f64| value.is_finite() && *value > 0.0;
        match self {
            Self::Box(lengths) => lengths.iter().all(positive),
            Self::Cylinder { radius, height } => positive(radius) && positive(height),
            Self::Sphere { radius } => positive(radius),
        }
    }
}

/// 📄️ A fixed-capacity receipt whose projection owns no dynamic backing.
pub struct GeometryReceipt { bytes: [u8; MAX_RECEIPT_BYTES], len: usize }

impl Write for GeometryReceipt {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(fmt::Error)?;
        let out = self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;
        out.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

impl GeometryReceipt {
    /// 📐️ Creates a metre-based IFC4 representation map.
    pub fn new(primitive: ReceiptPrimitive) -> Result<Self, &'static str> {
        if !primitive.is_valid() { return Err("positive finite primitive dimensions required"); }
        let mut receipt = Self { bytes: [0; MAX_RECEIPT_BYTES], len: 0 };
        receipt.write_model(primitive).map_err(|_| "IFC receipt exceeds bounded output")?;
        Ok(receipt)
    }
    fn write_model(&mut self, primitive: ReceiptPrimitive) -> fmt::Result {
        self.write_str("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Geometry receipt'),'2;1');\nFILE_NAME('geometry.ifc','2025-01-01T00:00:00',('semio'),('semio'),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCCARTESIANPOINT((0.,0.,0.));\n#2=IFCAXIS2PLACEMENT3D(#1,$,$);\n#3=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-5,#2,$);\n#4=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#5=IFCUNITASSIGNMENT((#4));\n#6=IFCPROJECT('0AAAAAAAAAAAAAAAAAAAAA',$,'Geometry receipt',$,$,$,$,(#3),#5);\n")?;
        let (representation, item) = match primitive {
            ReceiptPrimitive::Box([x, y, z]) => {
                writeln!(self, "#7=IFCBLOCK(#2,{x:.17E},{y:.17E},{z:.17E});")?;
                self.write_str("#8=IFCCSGSOLID(#7);\n")?;
                ("CSG", 8)
            }
            ReceiptPrimitive::Cylinder { radius, height } => {
                self.write_position(radius, 0.0)?;
                writeln!(self, "#13=IFCCIRCLEPROFILEDEF(.AREA.,$,$,{radius:.17E});")?;
                self.write_str("#14=IFCDIRECTION((0.,0.,1.));\n")?;
                writeln!(self, "#7=IFCEXTRUDEDAREASOLID(#13,#12,#14,{height:.17E});")?;
                ("SweptSolid", 7)
            }
            ReceiptPrimitive::Sphere { radius } => {
                self.write_position(radius, radius)?;
                writeln!(self, "#7=IFCSPHERE(#12,{radius:.17E});")?;
                self.write_str("#8=IFCCSGSOLID(#7);\n")?;
                ("CSG", 8)
            }
        };
        writeln!(self, "#9=IFCSHAPEREPRESENTATION(#3,'Body','{representation}',(#{item}));")?;
        self.write_str("#10=IFCREPRESENTATIONMAP(#2,#9);\nENDSEC;\nEND-ISO-10303-21;\n")
    }

    fn write_position(&mut self, radius: f64, z: f64) -> fmt::Result {
        writeln!(self, "#11=IFCCARTESIANPOINT(({radius:.17E},{radius:.17E},{z:.17E}));")?;
        self.write_str("#12=IFCAXIS2PLACEMENT3D(#11,$,$);\n")
    }

    pub fn as_bytes(&self) -> &[u8] { &self.bytes[..self.len] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn box_receipt_is_closed_and_bounded() {
        for dimensions in [[0.0,1.0,1.0],[-1.0,1.0,1.0],[f64::NAN,1.0,1.0],[f64::INFINITY,1.0,1.0]] { assert!(GeometryReceipt::new(ReceiptPrimitive::Box(dimensions)).is_err()); }
        let receipt = GeometryReceipt::new(ReceiptPrimitive::Box([2.0, 3.0, 4.0])).unwrap();
        let text = std::str::from_utf8(receipt.as_bytes()).unwrap();
        assert!(text.contains("IFCCSGSOLID(#7)"));
        assert!(text.contains("IFCREPRESENTATIONMAP(#2,#9)"));
        assert!(text.ends_with("END-ISO-10303-21;\n"));
    }
}
